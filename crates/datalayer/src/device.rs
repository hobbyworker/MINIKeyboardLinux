use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use domain::ports::{KeyboardDeviceRepository, LayerActions, LayerRead, LocalFuture, ReadAnswer};
use domain::{
    CommandSet, DeviceLogEvent, KeyAction, KeyboardConfiguration, KeyboardDeviceError, KeyboardIdentity,
    KeyboardLayout, LayerLighting, LogContent, RecordFormat,
};

use crate::channel::{ChannelProvider, ReportChannel, sleep};
use crate::log::DeviceLogStore;
use crate::protocols::plan::WritePlan;
use crate::protocols::{k884x, numbers, records};

/// Waits the given time; tests wait none.
pub type Pause = Rc<dyn Fn(Duration) -> LocalFuture<'static, ()>>;

/// Talks to whichever keyboard the channel provider has open, in the commands it takes.
pub struct KeyboardDevice {
    channels: Rc<dyn ChannelProvider>,
    log: DeviceLogStore,
    identify_timeout: Duration,
    reply_timeout: Duration,
    pause: Pause,
    /// Whether a lighting save on the 1189:8890 ends with the save that stops its key repeat — asked at every
    /// write, so a change in Preferences applies at once (`k8890::download_lighting`).
    prevents_lighting_key_repeat: Rc<dyn Fn() -> bool>,
}

impl KeyboardDevice {
    /// The cross-platform app waits 10 ms for the identification answer; here a slow keyboard gets 600 ms,
    /// and every other answer two seconds — the vendor tools wait for read answers without a limit. A keyboard
    /// that answers waits no longer; only one that doesn't answer does.
    pub fn new(channels: Rc<dyn ChannelProvider>, log: DeviceLogStore) -> Self {
        Self::with_timing(channels, log, Duration::from_millis(600), Duration::from_secs(2), Rc::new(sleep))
    }

    pub fn with_timing(
        channels: Rc<dyn ChannelProvider>,
        log: DeviceLogStore,
        identify_timeout: Duration,
        reply_timeout: Duration,
        pause: Pause,
    ) -> Self {
        Self { channels, log, identify_timeout, reply_timeout, pause, prevents_lighting_key_repeat: Rc::new(|| true) }
    }

    /// Where the device asks, at every write, whether to stop the 1189:8890's key repeat after a lighting save.
    #[must_use]
    pub fn with_lighting_repeat_guard(mut self, prevents: Rc<dyn Fn() -> bool>) -> Self {
        self.prevents_lighting_key_repeat = prevents;
        self
    }

    fn channel(&self) -> Result<Rc<dyn ReportChannel>, KeyboardDeviceError> {
        self.channels.open_channel().ok_or(KeyboardDeviceError::NotConnected)
    }

    async fn send(&self, payload: &[u8], channel: &dyn ReportChannel) -> Result<(), KeyboardDeviceError> {
        let report = channel.framing().frame(payload);
        self.log.append(LogContent::Output(report.clone()));
        let result = channel.write(report).await;
        if let Err(KeyboardDeviceError::WriteFailed { code }) = result {
            self.log.append(LogContent::Event(DeviceLogEvent::WriteFailed { code }));
        }
        result
    }

    async fn reply(&self, channel: &dyn ReportChannel, timeout: Duration) -> Option<Vec<u8>> {
        let reply = channel.next_reply(timeout).await?;
        self.log.append(LogContent::Input(reply.clone()));
        Some(reply)
    }

    async fn ask_identity(&self) -> Result<Option<KeyboardIdentity>, KeyboardDeviceError> {
        let channel = self.channel()?;
        channel.discard_pending_replies();
        self.send(&k884x::IDENTIFY, channel.as_ref()).await?;
        let Some(reply) = self.reply(channel.as_ref(), self.identify_timeout).await else { return Ok(None) };
        k884x::identity(&reply).map(Some).ok_or(KeyboardDeviceError::InvalidReply)
    }

    /// Records 1… in order, until the format's count — or until answers stop, after the first: a keyboard with fewer
    /// controls may send fewer. A control in those records whose answer didn't come, or holds a kind the app doesn't
    /// know, is unread; one beyond them is outside the read, neither read nor unread.
    async fn read_actions(
        &self,
        layer: usize,
        format: RecordFormat,
        layout: &KeyboardLayout,
    ) -> Result<LayerRead, KeyboardDeviceError> {
        let request = k884x::read_records(layer, format).ok_or(KeyboardDeviceError::Unsupported)?;
        let channel = self.channel()?;
        channel.discard_pending_replies();
        self.send(&request, channel.as_ref()).await?;
        let count = k884x::read_reply_count(format);
        let mut actions = LayerActions::new();
        for record_id in 1..=count {
            let Some(reply) = self.reply(channel.as_ref(), self.reply_timeout).await else {
                if record_id == 1 {
                    return Err(KeyboardDeviceError::NoReply);
                }
                break;
            };
            let record_id = u8::try_from(record_id).expect("at most 25 records");
            if let Some(control) = numbers::control_in_record(record_id, layout)
                && let Some(action) = records::decode(k884x::record(&reply), format)
            {
                actions.insert(control, action);
            }
        }
        let unread = layout
            .controls
            .iter()
            .copied()
            .filter(|control| {
                numbers::record(*control, layout).is_some_and(|record| usize::from(record) <= count)
                    && !actions.contains_key(control)
            })
            .collect();
        Ok(LayerRead { actions, unread })
    }

    /// Every answer is waited for, as a read waits, so none is left to be taken for the next request's.
    async fn read_answer(&self, format: RecordFormat) -> Result<ReadAnswer, KeyboardDeviceError> {
        let request = k884x::read_records(0, format).ok_or(KeyboardDeviceError::Unsupported)?;
        let channel = self.channel()?;
        channel.discard_pending_replies();
        self.send(&request, channel.as_ref()).await?;
        let count = k884x::read_reply_count(format);
        for received in 0..count {
            if self.reply(channel.as_ref(), self.reply_timeout).await.is_none() {
                return Ok(ReadAnswer { records: received, is_whole: false });
            }
        }
        Ok(ReadAnswer { records: count, is_whole: true })
    }

    async fn read_lighting(&self, layer: usize) -> Result<LayerLighting, KeyboardDeviceError> {
        let channel = self.channel()?;
        channel.discard_pending_replies();
        self.send(&k884x::read_lighting(layer), channel.as_ref()).await?;
        let reply = self.reply(channel.as_ref(), self.reply_timeout).await.ok_or(KeyboardDeviceError::NoReply)?;
        k884x::lighting_reply(&reply).ok_or(KeyboardDeviceError::InvalidReply)
    }

    async fn write(
        &self,
        configuration: &KeyboardConfiguration,
        commands: CommandSet,
        layout: &KeyboardLayout,
    ) -> Result<(), KeyboardDeviceError> {
        let plan = WritePlan::with_lighting_repeat_guard(
            configuration,
            commands,
            layout,
            (self.prevents_lighting_key_repeat)(),
        )?;
        let channel = self.channel()?;
        for step in plan.steps {
            self.send(&step.payload, channel.as_ref()).await?;
            if !step.pause_after.is_zero() {
                (self.pause)(step.pause_after).await;
            }
        }
        Ok(())
    }
}

impl KeyboardDeviceRepository for KeyboardDevice {
    fn ask_identity(&self) -> LocalFuture<'_, Result<Option<KeyboardIdentity>, KeyboardDeviceError>> {
        Box::pin(self.ask_identity())
    }

    fn read_actions<'a>(
        &'a self,
        layer: usize,
        format: RecordFormat,
        layout: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<LayerRead, KeyboardDeviceError>> {
        Box::pin(self.read_actions(layer, format, layout))
    }

    fn read_answer(&self, format: RecordFormat) -> LocalFuture<'_, Result<ReadAnswer, KeyboardDeviceError>> {
        Box::pin(self.read_answer(format))
    }

    fn stored_form(&self, action: &KeyAction, format: RecordFormat) -> Option<KeyAction> {
        records::stored_form(action, format)
    }

    fn read_lighting(&self, layer: usize) -> LocalFuture<'_, Result<LayerLighting, KeyboardDeviceError>> {
        Box::pin(self.read_lighting(layer))
    }

    fn write<'a>(
        &'a self,
        configuration: &'a KeyboardConfiguration,
        commands: CommandSet,
        layout: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<(), KeyboardDeviceError>> {
        Box::pin(self.write(configuration, commands, layout))
    }
}

impl fmt::Debug for KeyboardDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyboardDevice")
            .field("identify_timeout", &self.identify_timeout)
            .field("reply_timeout", &self.reply_timeout)
            .finish_non_exhaustive()
    }
}
