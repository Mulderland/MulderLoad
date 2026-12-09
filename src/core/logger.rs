use std::sync::{
    Arc, Mutex,
    mpsc::{self, Receiver, Sender},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
    Success,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogSource {
    Internal,
    Stdout,
    Stderr,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub source: LogSource,
    pub message: String,
}

#[derive(Clone)]
pub struct Logger {
    entries: Arc<Mutex<Vec<LogEntry>>>,
    sender: Sender<LogEntry>,
}

impl Logger {
    pub fn new() -> (Self, Receiver<LogEntry>) {
        let (sender, receiver) = mpsc::channel();

        let logger = Self { entries: Arc::new(Mutex::new(Vec::new())), sender };

        (logger, receiver)
    }

    fn log(&self, level: LogLevel, source: LogSource, message: impl Into<String>) {
        let entry = LogEntry { level, source, message: message.into() };

        if let Ok(mut entries) = self.entries.lock() {
            entries.push(entry.clone());
        }

        // Send log to UI
        let _ = self.sender.send(entry);
    }

    pub fn debug(&self, message: impl Into<String>) {
        self.log(LogLevel::Debug, LogSource::Internal, message);
    }

    pub fn info(&self, message: impl Into<String>) {
        self.log(LogLevel::Info, LogSource::Internal, message);
    }

    pub fn success(&self, message: impl Into<String>) {
        self.log(LogLevel::Success, LogSource::Internal, message);
    }

    pub fn warning(&self, message: impl Into<String>) {
        self.log(LogLevel::Warning, LogSource::Internal, message);
    }

    pub fn error(&self, message: impl Into<String>) {
        self.log(LogLevel::Error, LogSource::Internal, message);
    }

    pub fn stdout(&self, message: impl Into<String>) {
        self.log(LogLevel::Info, LogSource::Stdout, message);
    }

    pub fn stderr(&self, message: impl Into<String>) {
        self.log(LogLevel::Error, LogSource::Stderr, message);
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.entries.lock().map(|entries| entries.clone()).unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.clear();
        }
    }
}
