use std::time::Duration;

use crate::app::{App, AppResult, Screen};
use crate::event::Event as AppEvent;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Handles the key events and updates the state of [`App`]
pub fn handle_key_events(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match app.screen {
        Screen::Start => {
            match key_event.code {
                KeyCode::Esc => app.quit(),
                KeyCode::Up | KeyCode::Char('k') => {
                    app.select_previous_menu();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    app.select_next_menu();
                }
                KeyCode::Enter => {
                    app.execute_menu_option();
                }
                KeyCode::Char(ch) => {
                    if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                        app.quit();
                    } else {
                        // Handle shortcut keys
                        match ch {
                            't' | 'T' => app.screen = Screen::SetTimer,
                            'i' | 'I' => app.screen = Screen::Instructions,
                            'a' | 'A' => app.screen = Screen::About,
                            'q' | 'Q' => app.quit(),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        Screen::SetTimer => {
            if app.is_entering_custom {
                // Handle custom timer input
                match key_event.code {
                    KeyCode::Char(ch) => {
                        if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                            app.quit();
                        } else {
                            app.add_custom_timer_digit(ch);
                        }
                    }
                    KeyCode::Backspace => {
                        app.remove_custom_timer_digit();
                    }
                    KeyCode::Enter => {
                        app.confirm_custom_timer();
                        if !app.is_entering_custom {
                            app.screen = Screen::Typing;
                        }
                    }
                    KeyCode::Esc => {
                        app.cancel_custom_timer();
                    }
                    _ => {}
                }
            } else {
                // Handle timer selection
                match key_event.code {
                    KeyCode::Esc => app.screen = Screen::Start,
                    KeyCode::Up | KeyCode::Char('k') => {
                        app.select_previous_timer();
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        app.select_next_timer();
                    }
                    KeyCode::Enter => {
                        app.apply_timer_selection();
                        if !app.is_entering_custom {
                            app.screen = Screen::Typing;
                        }
                    }
                    KeyCode::Char(ch) => {
                        if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                            app.quit();
                        }
                    }
                    _ => {}
                }
            }
        }

        Screen::Instructions | Screen::About => match key_event.code {
            KeyCode::Esc => app.screen = Screen::Start,
            KeyCode::Char(ch) => {
                if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                    app.quit();
                }
            }
            _ => {}
        },
        Screen::Typing => match key_event.code {
            KeyCode::Esc => {
                app.quit();
            }
            KeyCode::Backspace => {
                if app.is_typing {
                    app.remove_char();
                }
            }
            KeyCode::Tab => {
                app.reset();
            }
            KeyCode::Char(ch) => {
                if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                    app.quit();
                }

                app.enter_char(ch);
                if !app.is_typing {
                    let _sender = app._sender.clone();
                    let duration_secs = app.timer_duration.to_seconds();
                    let timer_handle = tokio::spawn(async move {
                        let mut countdown = 0;
                        while countdown < duration_secs {
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            _sender.send(AppEvent::Tick).unwrap();
                            countdown += 1;
                        }
                    });
                    app.timer_handle = Some(timer_handle);
                    app.is_typing = true;
                }
            }
            _ => {}
        },
        Screen::Result => match key_event.code {
            KeyCode::Esc => app.quit(),
            KeyCode::Tab => {
                app.reset();
            }
            KeyCode::Char(ch) => {
                if (ch == 'c' || ch == 'C') && key_event.modifiers == KeyModifiers::CONTROL {
                    app.quit();
                }
            }
            _ => {}
        },
    }

    Ok(())
}
