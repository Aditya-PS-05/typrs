use std::error;

use ratatui::{
    style::{self, Color, Style, Stylize},
    text::Span,
};
use tokio::{sync::mpsc::UnboundedSender, task::JoinHandle};

use crate::{event::Event, utils::gen_text};

/// Application result type.
pub type AppResult<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, PartialEq)]
pub enum Screen {
    Start,
    SetTimer,
    Instructions,
    About,
    Typing,
    Result,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuOption {
    SetTimer,
    Instructions,
    About,
    Quit,
}

impl MenuOption {
    pub fn all() -> Vec<MenuOption> {
        vec![
            MenuOption::SetTimer,
            MenuOption::Instructions,
            MenuOption::About,
            MenuOption::Quit,
        ]
    }

    pub fn display(&self) -> &str {
        match self {
            MenuOption::SetTimer => "Set Timer",
            MenuOption::Instructions => "Instructions",
            MenuOption::About => "About",
            MenuOption::Quit => "Quit",
        }
    }

    pub fn shortcut(&self) -> &str {
        match self {
            MenuOption::SetTimer => "t",
            MenuOption::Instructions => "i",
            MenuOption::About => "a",
            MenuOption::Quit => "q",
        }
    }
}

enum CursorMovement {
    Forwards,
    Backwards,
}

/// Timer duration options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerDuration {
    Seconds30,
    Minutes1,
    Minutes5,
    Minutes10,
    Minutes20,
    Minutes30,
    Custom(usize),
}

impl TimerDuration {
    pub fn to_seconds(&self) -> usize {
        match self {
            TimerDuration::Seconds30 => 30,
            TimerDuration::Minutes1 => 60,
            TimerDuration::Minutes5 => 300,
            TimerDuration::Minutes10 => 600,
            TimerDuration::Minutes20 => 1200,
            TimerDuration::Minutes30 => 1800,
            TimerDuration::Custom(secs) => *secs,
        }
    }

    pub fn display(&self) -> String {
        match self {
            TimerDuration::Seconds30 => "30s".to_string(),
            TimerDuration::Minutes1 => "1min".to_string(),
            TimerDuration::Minutes5 => "5min".to_string(),
            TimerDuration::Minutes10 => "10min".to_string(),
            TimerDuration::Minutes20 => "20min".to_string(),
            TimerDuration::Minutes30 => "30min".to_string(),
            TimerDuration::Custom(secs) => format!("{}s", secs),
        }
    }
}

/// Application.
#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub is_typing: bool,
    pub text: String,
    pub span_vec: Vec<Span<'static>>,
    pub cursor_idx: usize,
    pub countdown: usize,
    pub key_count: f64,
    pub exit: bool,
    pub _sender: UnboundedSender<Event>,
    pub timer_handle: Option<JoinHandle<()>>,
    pub timer_duration: TimerDuration,
    pub selected_timer_option: usize,
    pub custom_timer_input: String,
    pub is_entering_custom: bool,
    pub selected_menu_option: usize,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(_sender: UnboundedSender<Event>) -> Self {
        let text = gen_text();

        let span_vec = string_to_spans(&text);

        let mut app = Self {
            screen: Screen::Start,
            text,
            span_vec,
            cursor_idx: 0,
            key_count: 0.0,
            countdown: 0,
            exit: false,
            is_typing: false,
            _sender,
            timer_handle: None,
            timer_duration: TimerDuration::Seconds30,
            selected_timer_option: 0,
            custom_timer_input: String::new(),
            is_entering_custom: false,
            selected_menu_option: 0,
        };

        app.paint_cursor(0, true);

        return app;
    }

    /// Handles timer tick event
    pub fn tick(&mut self) {
        self.countdown += 1;
        if self.countdown >= self.timer_duration.to_seconds() {
            self.screen = Screen::Result
        }
    }

    /// Get available timer options
    pub fn get_timer_options() -> Vec<TimerDuration> {
        vec![
            TimerDuration::Seconds30,
            TimerDuration::Minutes1,
            TimerDuration::Minutes5,
            TimerDuration::Minutes10,
            TimerDuration::Minutes20,
            TimerDuration::Minutes30,
        ]
    }

    /// Move timer selection up
    pub fn select_previous_timer(&mut self) {
        if self.selected_timer_option > 0 {
            self.selected_timer_option -= 1;
        }
    }

    /// Move timer selection down
    pub fn select_next_timer(&mut self) {
        let options_count = Self::get_timer_options().len() + 1; // +1 for custom option
        if self.selected_timer_option < options_count - 1 {
            self.selected_timer_option += 1;
        }
    }

    /// Apply selected timer
    pub fn apply_timer_selection(&mut self) {
        let options = Self::get_timer_options();
        if self.selected_timer_option < options.len() {
            self.timer_duration = options[self.selected_timer_option];
        } else {
            // Custom option selected
            self.is_entering_custom = true;
        }
    }

    /// Add digit to custom timer input
    pub fn add_custom_timer_digit(&mut self, ch: char) {
        if ch.is_ascii_digit() && self.custom_timer_input.len() < 5 {
            self.custom_timer_input.push(ch);
        }
    }

    /// Remove last digit from custom timer input
    pub fn remove_custom_timer_digit(&mut self) {
        self.custom_timer_input.pop();
    }

    /// Confirm custom timer input
    pub fn confirm_custom_timer(&mut self) {
        if let Ok(seconds) = self.custom_timer_input.parse::<usize>() {
            if seconds > 0 {
                self.timer_duration = TimerDuration::Custom(seconds);
                self.is_entering_custom = false;
            }
        }
    }

    /// Cancel custom timer input
    pub fn cancel_custom_timer(&mut self) {
        self.is_entering_custom = false;
        self.custom_timer_input.clear();
    }

    /// Move menu selection up
    pub fn select_previous_menu(&mut self) {
        if self.selected_menu_option > 0 {
            self.selected_menu_option -= 1;
        }
    }

    /// Move menu selection down
    pub fn select_next_menu(&mut self) {
        let menu_count = MenuOption::all().len();
        if self.selected_menu_option < menu_count - 1 {
            self.selected_menu_option += 1;
        }
    }

    /// Execute selected menu option
    pub fn execute_menu_option(&mut self) {
        let options = MenuOption::all();
        if let Some(option) = options.get(self.selected_menu_option) {
            match option {
                MenuOption::SetTimer => self.screen = Screen::SetTimer,
                MenuOption::Instructions => self.screen = Screen::Instructions,
                MenuOption::About => self.screen = Screen::About,
                MenuOption::Quit => self.quit(),
            }
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.exit = true;
    }

    pub fn enter_char(&mut self, ch: char) {
        if let Some(equal) = self.char_match(ch) {
            if equal {
                self.key_count += 1.0;
            }
            self.update_span(self.cursor_idx, equal);
            self.move_cursor(CursorMovement::Forwards);
            self.paint_cursor(self.cursor_idx, true);
        };
    }

    /// Move cursor position
    fn move_cursor(&mut self, movement: CursorMovement) {
        match movement {
            CursorMovement::Forwards => {
                self.cursor_idx = self.cursor_idx.saturating_add(1);
            }
            CursorMovement::Backwards => {
                if self.cursor_idx == 0 {
                    return;
                }

                self.cursor_idx = self.cursor_idx.saturating_sub(1);
            }
        }
    }

    /// basically handle backspace
    pub fn remove_char(&mut self) {
        self.paint_cursor(self.cursor_idx, false);
        self.move_cursor(CursorMovement::Backwards);
        self.paint_cursor(self.cursor_idx, true);
    }

    /// check if the input matches the character at current index
    fn char_match(&self, want: char) -> Option<bool> {
        self.span_vec.get(self.cursor_idx).map(|span| {
            let got = span.to_string().chars().next().unwrap_or('\n');
            if got == want {
                return true;
            } else {
                return false;
            }
        })
    }

    fn update_span(&mut self, idx: usize, matched: bool) {
        let color = if matched { Color::Green } else { Color::Red };
        let span = self.span_vec.get(idx);
        if let Some(span) = span {
            let span = span.clone();
            self.span_vec[idx] = span.style(Style::new().fg(color)).not_underlined();
        }
    }

    fn paint_cursor(&mut self, idx: usize, paint: bool) {
        if idx > self.span_vec.len() - 1 {
            return;
        }

        let span = self.span_vec.get(idx);
        if let Some(span) = span {
            let span = span.clone();
            match paint {
                true => self.span_vec[idx] = span.style(Style::new()).underlined(),
                false => self.span_vec[idx] = span.style(Style::new()).not_underlined(),
            }
        }
    }

    pub fn reset(&mut self) {
        self.screen = Screen::Start;
        self.text = gen_text();
        self.span_vec = string_to_spans(&self.text);
        self.cursor_idx = 0;
        self.key_count = 0.0;
        self.countdown = 0;
        self.is_typing = false;
        self.selected_timer_option = 0;
        self.custom_timer_input.clear();
        self.is_entering_custom = false;
        if let Some(timer_handler) = &self.timer_handle {
            timer_handler.abort();
        }
    }
}

fn string_to_spans(text: &String) -> Vec<Span<'static>> {
    let span_vec: Vec<Span<'static>> = text
        .chars()
        .map(|f| Span::styled(f.to_string(), Style::new().fg(style::Color::DarkGray)))
        .collect();

    span_vec
}
