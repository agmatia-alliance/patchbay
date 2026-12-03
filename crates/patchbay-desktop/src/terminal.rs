use cosmic::Element;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{
    Space, button, column, container, divider, layer_container, row, scrollable, text, text_input,
};

#[derive(Debug, Clone)]
pub enum TerminalMessage {
    InputChanged(String),
    Submit,
    Clear,
}

pub struct TerminalSession {
    pub session_id: String,
    lines: Vec<String>,
    input: String,
}

impl TerminalSession {
    pub fn new(session_id: impl Into<String>) -> Self {
        let session_id = session_id.into();
        let lines = vec![
            format!("[session] Attached to {session_id}"),
            "[hint] Built-in commands: help, clear — or run any local shell command".into(),
        ];

        Self {
            session_id,
            lines,
            input: String::new(),
        }
    }

    pub fn update(&mut self, message: TerminalMessage) {
        match message {
            TerminalMessage::InputChanged(val) => {
                self.input = val;
            }
            TerminalMessage::Clear => {
                self.lines.clear();
            }
            TerminalMessage::Submit => {
                let cmd = self.input.trim().to_string();
                if cmd.is_empty() {
                    return;
                }

                self.lines.push(format!("$ {cmd}"));
                self.input.clear();

                match cmd.as_str() {
                    "clear" => self.lines.clear(),
                    "help" => self
                        .lines
                        .push("Built-in: clear, help. Other inputs execute in host shell.".into()),
                    _ => self.exec_local_shell(&cmd),
                }
            }
        }
    }

    fn exec_local_shell(&mut self, cmd: &str) {
        let shell = if cfg!(target_os = "windows") {
            "cmd"
        } else {
            "sh"
        };
        let flag = if cfg!(target_os = "windows") {
            "/C"
        } else {
            "-c"
        };

        match std::process::Command::new(shell).args([flag, cmd]).output() {
            Ok(out) => {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    self.lines.push(line.to_string());
                }
                for line in String::from_utf8_lossy(&out.stderr).lines() {
                    self.lines.push(format!("[stderr] {line}"));
                }
            }
            Err(e) => self.lines.push(format!("[error] {e}")),
        }
    }

    pub fn view(&self) -> Element<'_, TerminalMessage> {
        let mono = cosmic::font::mono();

        let toolbar = row![
            text::caption(format!("PTY • {}", self.session_id)),
            Space::new().width(Length::Fill),
            text::caption("UTF-8"),
            button::text("Clear").on_press(TerminalMessage::Clear),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let mut output = column![].spacing(4).width(Length::Fill);
        for line in &self.lines {
            output = output.push(text(line).font(mono).size(13));
        }

        let prompt = row![
            text("$").font(mono).size(13),
            text_input("Enter command...", &self.input)
                .on_input(TerminalMessage::InputChanged)
                .on_submit(|_| TerminalMessage::Submit)
                .width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        layer_container(
            column![
                toolbar,
                divider::horizontal::default(),
                scrollable(container(output).padding([8, 4])).height(Length::Fill),
                divider::horizontal::default(),
                prompt,
            ]
            .spacing(8)
            .height(Length::Fill),
        )
        .layer(Layer::Secondary)
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
