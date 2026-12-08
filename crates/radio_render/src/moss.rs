use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde_json::json;

use crate::selection::Voice;
use crate::{MAX_DURATION_FACTOR, Result, SCRIPT_CHARS_PER_SECOND, audio, expected_seconds};

const STALE_AFTER: Duration = Duration::from_secs(60 * 60);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(600);
const FRAME_BUDGET: u32 = 512;
const SAMPLES_PER_FRAME: usize = 1_920;
// The pinned MOSS-TTS Delay decoder spends 32 steps on its codebook delay.
const DELAY_STEPS: u32 = 32;
const MAX_AUDIO_FRAMES: u32 = FRAME_BUDGET - DELAY_STEPS;
const FRAMES_PER_SECOND: f64 = audio::SOURCE_RATE as f64 / SAMPLES_PER_FRAME as f64;
const EXTRA_SILENCE_SECONDS: f64 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Take {
    Standard,
    Cooler,
    WavOnly,
}

#[derive(Debug)]
pub(crate) struct FrameLimit {
    generated: u32,
    limit: u32,
}

impl std::fmt::Display for FrameLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "MOSS reached the frame limit ({} generated frames, cap {})",
            self.generated, self.limit
        )
    }
}

impl std::error::Error for FrameLimit {}

impl Take {
    pub const ALL: [Self; 3] = [Self::Standard, Self::Cooler, Self::WavOnly];

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "initial",
            Self::Cooler => "cooler retry",
            Self::WavOnly => "final retry",
        }
    }

    pub fn alternate(self) -> Self {
        match self {
            Self::Standard => Self::WavOnly,
            Self::Cooler | Self::WavOnly => Self::Standard,
        }
    }

    fn sampling(self, limits: FrameLimits, previous_attempts: u64) -> serde_json::Value {
        let seed = match self {
            Self::Standard => 4101,
            Self::Cooler => 4103,
            Self::WavOnly => 4105,
        };
        let mut sampling = json!({
            "seed": seed + 2 * previous_attempts,
            "min_audio_frames": limits.minimum,
            "max_audio_frames": limits.maximum,
        });
        if self != Self::Standard {
            sampling["text_temperature"] = json!(0.65);
            sampling["audio_temperature"] = json!(1.3);
        }
        sampling
    }
}

fn estimated_audio_frames(line: &str) -> u32 {
    // Leave room for removable dead air beyond the duration guard.
    let seconds = MAX_DURATION_FACTOR * expected_seconds(line) + EXTRA_SILENCE_SECONDS;
    (seconds * FRAMES_PER_SECOND).ceil() as u32
}

pub(crate) fn audio_frame_limit(line: &str) -> u32 {
    estimated_audio_frames(line).min(MAX_AUDIO_FRAMES)
}

#[derive(Clone, Copy)]
pub(crate) struct FrameLimits {
    pub minimum: u32,
    pub maximum: u32,
}

pub(crate) fn with_larger_caps<T>(
    initial: FrameLimits,
    mut generate: impl FnMut(FrameLimits) -> Result<T>,
) -> Result<T> {
    let mut result = generate(initial);
    let mut maximum = initial.maximum;
    for cap in [(maximum * 3).div_ceil(2), maximum * 2] {
        let cap = cap.min(MAX_AUDIO_FRAMES);
        if cap == maximum || !result.as_ref().is_err_and(|error| error.is::<FrameLimit>()) {
            break;
        }
        maximum = cap;
        result = generate(FrameLimits { maximum, ..initial });
    }
    result
}

pub(crate) fn exceeds_frame_budget(line: &str) -> bool {
    estimated_audio_frames(line) > MAX_AUDIO_FRAMES
}

pub(crate) fn chunk_char_budget() -> usize {
    // Target two thirds of the maximum so a slow delivery still has room.
    let seconds = f64::from(MAX_AUDIO_FRAMES * 2 / 3) / FRAMES_PER_SECOND - EXTRA_SILENCE_SECONDS;
    (seconds * SCRIPT_CHARS_PER_SECOND / MAX_DURATION_FACTOR) as usize
}

pub struct MossOptions {
    pub server: PathBuf,
    pub weights: PathBuf,
    pub gpu_lock: PathBuf,
    pub gpu_wait: Duration,
    pub aux_cpu: bool,
    pub external_gpu_lock: bool,
}

/// Whether a running `radio render` holds the GPU lock. It keeps an OS lock on
/// the file, which a leftover or hand-made lock file does not have.
pub(crate) fn gpu_lock_held(path: &Path) -> Result<bool> {
    let file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("{}: {error}", path.display()).into()),
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(format!("{}: {error}", path.display()).into()),
    }
}

struct GpuLock {
    path: PathBuf,
    file: File,
}

impl GpuLock {
    fn acquire(path: &Path, deadline: Instant) -> Result<Self> {
        loop {
            match OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(file) => {
                    let mut lock = Self {
                        path: path.to_owned(),
                        file,
                    };
                    lock.file.try_lock()?;
                    writeln!(lock.file, "radio render PID {}", std::process::id())?;
                    return Ok(lock);
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    if let Ok(file) = OpenOptions::new().write(true).open(path)
                        && file.try_lock().is_ok()
                        && is_stale(&file)
                        && fs::metadata(path).and_then(|m| m.modified()).ok()
                            == file.metadata().and_then(|m| m.modified()).ok()
                    {
                        fs::remove_file(path)?;
                        continue;
                    }
                    wait_until(deadline, &format!("GPU lock {}", path.display()))?;
                }
                Err(error) => return Err(format!("{}: {error}", path.display()).into()),
            }
        }
    }

    fn refresh(&self) -> Result<()> {
        self.file.set_modified(SystemTime::now())?;
        Ok(())
    }
}

fn is_stale(file: &File) -> bool {
    file.metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|time| time.elapsed().is_ok_and(|age| age >= STALE_AFTER))
}

impl Drop for GpuLock {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.path) {
            eprintln!("radio render: release {}: {error}", self.path.display());
        }
    }
}

fn wait_until(deadline: Instant, reason: &str) -> Result<()> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(format!("timed out waiting for {reason}").into());
    }
    eprintln!("radio render: waiting for {reason}");
    thread::sleep(remaining.min(Duration::from_secs(10)));
    Ok(())
}

fn wait_for_memory(aux_cpu: bool, deadline: Instant, lock: Option<&GpuLock>) -> Result<()> {
    let minimum_mib = if aux_cpu { 10_000 } else { 14_350 };
    loop {
        if let Some(lock) = lock {
            lock.refresh()?;
        }
        let output = Command::new("nvidia-smi")
            .args(["--query-gpu=memory.free", "--format=csv,noheader,nounits"])
            .output()?;
        if !output.status.success() {
            return Err(format!("nvidia-smi: {}", String::from_utf8_lossy(&output.stderr)).into());
        }
        let free = std::str::from_utf8(&output.stdout)?
            .lines()
            .filter_map(|line| line.trim().parse::<u32>().ok())
            .max()
            .ok_or("nvidia-smi reported no available memory figures")?;
        if free >= minimum_mib {
            eprintln!("radio render: {free} MiB GPU memory free, starting MOSS");
            return Ok(());
        }
        wait_until(
            deadline,
            &format!("{minimum_mib} MiB GPU memory ({free} MiB free)"),
        )?;
    }
}

pub(crate) struct Moss<'a> {
    options: &'a MossOptions,
    server: Option<Server>,
    lock: Option<GpuLock>,
    log: PathBuf,
    last_wav: Vec<u8>,
}

impl<'a> Moss<'a> {
    pub fn new(options: &'a MossOptions, log: PathBuf) -> Self {
        Self {
            options,
            server: None,
            lock: None,
            log,
            last_wav: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.server = None;
    }

    pub fn last_wav(&self) -> &[u8] {
        &self.last_wav
    }

    pub fn ready(&mut self) -> Result<()> {
        if let Some(server) = &mut self.server
            && server.child.try_wait()?.is_none()
        {
            return self.refresh();
        }
        self.reset();
        let server = fs::canonicalize(&self.options.server)
            .map_err(|error| format!("{}: {error}", self.options.server.display()))?;
        let weights = fs::canonicalize(&self.options.weights)
            .map_err(|error| format!("{}: {error}", self.options.weights.display()))?;
        let deadline = Instant::now() + self.options.gpu_wait;
        if !self.options.external_gpu_lock && self.lock.is_none() {
            self.lock = Some(GpuLock::acquire(&self.options.gpu_lock, deadline)?);
        }
        wait_for_memory(self.options.aux_cpu, deadline, self.lock.as_ref())?;
        self.server = Some(Server::start(
            &server,
            &weights,
            self.options.aux_cpu,
            &self.log,
        )?);
        Ok(())
    }

    fn refresh(&self) -> Result<()> {
        if let Some(lock) = &self.lock {
            lock.refresh()?;
        }
        Ok(())
    }

    pub fn generate(
        &mut self,
        line: &str,
        voice: &Voice,
        take: Take,
        previous_attempts: u64,
        timeout: Duration,
        limits: FrameLimits,
    ) -> Result<Vec<f32>> {
        self.last_wav.clear();
        let server = self.server.as_ref().ok_or("MOSS server is not ready")?;
        // Continuation can repeat the transcript. The final attempt still
        // conditions on the same voice WAV but omits the transcript prefix.
        let continuation = voice.continuation && take != Take::WavOnly;
        let text = if continuation {
            format!("{} {line}", voice.text)
        } else {
            line.to_owned()
        };
        let request = json!({
            "text": text,
            "reference_wav_b64": voice.wav_b64,
            "continuation_prefix": continuation,
            "max_new_tokens": FRAME_BUDGET,
            "sampling": take.sampling(limits, previous_attempts),
        });
        let agent = agent(timeout);
        let mut response = agent
            .post(format!("{}/tts", server.url))
            .send_json(request)?;
        if !response.status().is_success() {
            let status = response.status();
            let detail = response
                .body_mut()
                .with_config()
                .limit(4096)
                .read_to_string()?;
            return Err(format!("MOSS HTTP {status}: {detail}").into());
        }
        let frames: u32 = response
            .headers()
            .get("X-MOSS-Audio-Frames")
            .ok_or("MOSS response is missing the audio-frame count")?
            .to_str()?
            .parse()?;
        self.last_wav = response
            .body_mut()
            .with_config()
            .limit(4_000_000)
            .read_to_vec()?;
        let samples = audio::read_wav(std::io::Cursor::new(&self.last_wav))?;
        // The server's frame count includes the reference in continuation
        // mode, but its WAV has already had the reference trimmed.
        let generated = if continuation {
            samples.len().div_ceil(SAMPLES_PER_FRAME) as u32
        } else {
            frames
        };
        if generated >= limits.maximum {
            return Err(FrameLimit {
                generated,
                limit: limits.maximum,
            }
            .into());
        }
        Ok(samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_limit_grows_with_spoken_text_and_stays_within_token_budget() {
        let short = audio_frame_limit("You're up.");
        assert!(short < audio_frame_limit("Back to it. Lock in. Already."));
        assert!(short > (MAX_DURATION_FACTOR * 1_000.0 / 80.0) as u32);
        assert_eq!(
            audio_frame_limit(&"a".repeat(600)),
            FRAME_BUDGET - DELAY_STEPS
        );
    }

    #[test]
    fn retries_frame_limit_with_wider_caps_and_stops_on_success() {
        let mut used = Vec::new();
        let result = with_larger_caps(
            FrameLimits {
                minimum: 4,
                maximum: 107,
            },
            |limits| {
                assert_eq!(limits.minimum, 4);
                used.push(limits.maximum);
                if limits.maximum >= 200 {
                    Ok("read")
                } else {
                    Err(FrameLimit {
                        generated: limits.maximum + 1,
                        limit: limits.maximum,
                    }
                    .into())
                }
            },
        );
        assert_eq!(result.unwrap(), "read");
        assert_eq!(used, [107, 161, 214]);
    }

    #[test]
    fn never_repeats_the_ceiling_or_retries_unrelated_errors() {
        let mut used = Vec::new();
        let result = with_larger_caps(
            FrameLimits {
                minimum: 0,
                maximum: 400,
            },
            |limits| {
                used.push(limits.maximum);
                Err::<(), _>(
                    FrameLimit {
                        generated: limits.maximum,
                        limit: limits.maximum,
                    }
                    .into(),
                )
            },
        );
        assert!(result.unwrap_err().is::<FrameLimit>());
        assert_eq!(used, [400, MAX_AUDIO_FRAMES]);

        used.clear();
        let result = with_larger_caps(
            FrameLimits {
                minimum: 0,
                maximum: 107,
            },
            |limits| {
                used.push(limits.maximum);
                Err::<(), _>(audio::InaudibleWav.into())
            },
        );
        assert!(result.unwrap_err().is::<audio::InaudibleWav>());
        assert_eq!(used, [107]);
    }
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .build()
        .into()
}

struct Server {
    child: Child,
    url: String,
    #[cfg(windows)]
    _job: windows_job::Job,
}

impl Server {
    fn start(exe: &Path, weights: &Path, aux_cpu: bool, log: &Path) -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let port = listener.local_addr()?.port();
        let logfile = OpenOptions::new().create(true).append(true).open(log)?;
        let mut cmd = Command::new(exe);
        cmd.arg("--model")
            .arg(weights)
            .args([
                "--host",
                "127.0.0.1",
                "--port",
                &port.to_string(),
                "--no-webui",
                "--n-gpu-layers",
                "-1",
                "--n-ctx",
                "2048",
            ])
            .stdin(Stdio::null())
            .stdout(logfile.try_clone()?)
            .stderr(logfile);
        if aux_cpu {
            cmd.arg("--aux-cpu");
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        }
        drop(listener);
        #[allow(unused_mut)]
        let mut child = cmd.spawn()?;
        #[cfg(windows)]
        let job = match windows_job::Job::attach(&child) {
            Ok(job) => job,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        let mut server = Self {
            child,
            url: format!("http://127.0.0.1:{port}"),
            #[cfg(windows)]
            _job: job,
        };
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        let health = format!("{}/health", server.url);
        let client = agent(Duration::from_secs(1));
        while server.child.try_wait()?.is_none() && Instant::now() < deadline {
            if let Ok(mut response) = client.get(&health).call()
                && response.status().is_success()
                && response
                    .body_mut()
                    .read_to_string()
                    .is_ok_and(|body| body.trim() == "ok")
            {
                return Ok(server);
            }
            thread::sleep(Duration::from_millis(250));
        }
        Err(format!(
            "MOSS server failed readiness (status {:?}). See {}",
            server.child.try_wait()?,
            log.display()
        )
        .into())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
mod windows_job {
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    use crate::Result;

    // Closing this handle also terminates the server after an abrupt CLI exit.
    pub(super) struct Job(HANDLE);

    impl Job {
        pub fn attach(child: &Child) -> Result<Self> {
            // Both handles are valid for the duration of these Win32 calls.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    return Err(io::Error::last_os_error().into());
                }
                let job = Self(handle);
                let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                if SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                ) == 0
                    || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
                {
                    return Err(io::Error::last_os_error().into());
                }
                Ok(job)
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // The job owns this handle.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
