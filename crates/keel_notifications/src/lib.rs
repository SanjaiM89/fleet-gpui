use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub id: u64,
    pub message: String,
    pub severity: Severity,
    pub created_ms: u64,
    pub dismissed: bool,
}

#[derive(Debug, Default)]
pub struct NotificationCenter {
    next_id: u64,
    items: Vec<Notification>,
}

impl NotificationCenter {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push(&mut self, severity: Severity, message: impl Into<String>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let created_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.items.push(Notification {
            id,
            message: message.into(),
            severity,
            created_ms,
            dismissed: false,
        });
        id
    }
    pub fn dismiss(&mut self, id: u64) {
        if let Some(n) = self.items.iter_mut().find(|n| n.id == id) {
            n.dismissed = true;
        }
    }
    pub fn active(&self) -> impl Iterator<Item = &Notification> {
        self.items.iter().filter(|n| !n.dismissed)
    }
    pub fn all(&self) -> &[Notification] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_and_dismiss() {
        let mut c = NotificationCenter::new();
        let id = c.push(Severity::Info, "hi");
        assert_eq!(c.active().count(), 1);
        c.dismiss(id);
        assert_eq!(c.active().count(), 0);
        assert_eq!(c.all().len(), 1);
    }
}
