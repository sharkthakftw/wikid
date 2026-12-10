use crate::app::App;

impl App {
    pub fn copy_with_status(&mut self, label: &str, text: &str) -> bool {
        let ok = crate::clipboard::copy_to_clipboard(text);
        if ok {
            self.set_status_message(format!("copied {}: {}", label, text));
        } else {
            self.set_status_message("failed to copy (no clipboard backend found)");
        }
        ok
    }

    pub fn set_status_message(&mut self, msg: impl Into<String>) {
        self.status_message.set(msg);
    }
}
