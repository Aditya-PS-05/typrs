use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, MenuOption, Screen};

fn get_paragraph<'a>(title: &'a str, text: Vec<Span<'a>>) -> Paragraph<'a> {
    Paragraph::new(Text::from(Line::from(text).style(Style::default())))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::symmetric(3, 2))
                .title(title)
                .title_alignment(Alignment::Center),
        )
        .wrap(Wrap { trim: true })
}

fn render_start_screen(body_rect: Rect, app: &mut App, frame: &mut Frame) {
    let chunks = Layout::vertical([
        Constraint::Percentage(30),
        Constraint::Percentage(50),
        Constraint::Percentage(20),
    ])
    .split(body_rect);

    // Large ASCII art title at the top
    let title_lines = vec![
        Line::from(""),
        Line::from(""),
        Line::from(vec![Span::styled(
            "████████╗██╗████████╗███████╗",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "╚══██╔══╝██║╚══██╔══╝██╔════╝",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ███████╗",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ╚════██║",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ███████║",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            "   ╚═╝   ╚═╝   ╚═╝   ╚══════╝",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "(Touch) Typing In Terminal Space",
            Style::default().fg(Color::Gray).italic(),
        )]),
    ];

    let title = Paragraph::new(title_lines)
        .alignment(Alignment::Center)
        .block(Block::default());
    frame.render_widget(title, chunks[0]);

    // Menu options - create a centered container
    let menu_area = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
    ])
    .split(chunks[1])[1];

    let menu_options = MenuOption::all();
    let mut menu_lines = vec![
        Line::from(""),
        Line::from(""),
    ];

    for (idx, option) in menu_options.iter().enumerate() {
        let is_selected = idx == app.selected_menu_option;

        let icon = match option {
            MenuOption::SetTimer => "⏱",
            MenuOption::Instructions => "📖",
            MenuOption::About => "ℹ",
            MenuOption::Quit => "🚪",
        };

        let line = if is_selected {
            Line::from(vec![
                Span::styled(" ▶ ", Style::default().fg(Color::Green)),
                Span::styled(
                    icon,
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", Style::default()),
                Span::styled(
                    format!("{:<25}", option.display()),
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    option.shortcut(),
                    Style::default()
                        .fg(Color::Magenta),
                ),
            ])
        } else {
            Line::from(vec![
                Span::from("   "),
                Span::styled(icon, Style::default().fg(Color::White)),
                Span::from("  "),
                Span::styled(
                    format!("{:<25}", option.display()),
                    Style::default().fg(Color::White),
                ),
                Span::styled(
                    option.shortcut(),
                    Style::default()
                        .fg(Color::Magenta),
                ),
            ])
        };
        menu_lines.push(line);
    }

    let menu = Paragraph::new(menu_lines)
        .alignment(Alignment::Left)
        .block(Block::default());
    frame.render_widget(menu, menu_area);

    // Footer with version info
    let footer_area = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
    ])
    .split(chunks[2])[1];

    let footer_lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("🚀 ", Style::default().fg(Color::Magenta)),
            Span::styled("v0.0.2", Style::default().fg(Color::Magenta)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("📅 ", Style::default().fg(Color::Blue)),
            Span::styled(
                "2025-01-11",
                Style::default().fg(Color::Blue),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("👤 ", Style::default().fg(Color::Yellow)),
            Span::styled(
                "By stuckinforloop",
                Style::default().fg(Color::Yellow),
            ),
        ]),
    ];

    let footer = Paragraph::new(footer_lines)
        .alignment(Alignment::Left)
        .block(Block::default());
    frame.render_widget(footer, footer_area);
}

fn render_set_timer_screen(body_rect: Rect, app: &mut App, frame: &mut Frame) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(10),
        Constraint::Length(2),
    ])
    .split(body_rect);

    // Title
    let title = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            "⏱  Set Timer Duration",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
    ])
    .alignment(Alignment::Center);
    frame.render_widget(title, chunks[0]);

    // Timer selection or custom input
    if app.is_entering_custom {
        let custom_text = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled("Enter custom duration in seconds: ", Style::default()),
                Span::styled(
                    &app.custom_timer_input,
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("_", Style::default().fg(Color::Yellow)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::from("Press "),
                Span::styled("Enter", Style::default().bold()),
                Span::from(" to confirm or "),
                Span::styled("Esc", Style::default().bold()),
                Span::from(" to cancel"),
            ]),
        ];
        let custom_input = Paragraph::new(custom_text)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Custom Timer ")
                    .title_alignment(Alignment::Center),
            );
        frame.render_widget(custom_input, chunks[1]);
    } else {
        // Timer options as a centered paragraph
        let timer_options = App::get_timer_options();
        let mut lines = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "Select Timer Duration",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
        ];

        for (idx, duration) in timer_options.iter().enumerate() {
            let line = if idx == app.selected_timer_option {
                Line::from(vec![
                    Span::styled("  ▶ ", Style::default().fg(Color::Green)),
                    Span::styled(
                        duration.display(),
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                ])
            } else {
                Line::from(vec![
                    Span::from("    "),
                    Span::styled(duration.display(), Style::default().fg(Color::White)),
                ])
            };
            lines.push(line);
        }

        // Add custom option
        let custom_idx = timer_options.len();
        let custom_line = if custom_idx == app.selected_timer_option {
            Line::from(vec![
                Span::styled("  ▶ ", Style::default().fg(Color::Green)),
                Span::styled(
                    "Custom",
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
            ])
        } else {
            Line::from(vec![
                Span::from("    "),
                Span::styled("Custom", Style::default().fg(Color::White)),
            ])
        };
        lines.push(custom_line);

        let timer_selection = Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(Block::default());

        frame.render_widget(timer_selection, chunks[1]);
    }

    // Instructions
    let instructions = if app.is_entering_custom {
        vec![]
    } else {
        vec![Line::from(vec![
            Span::from("Use "),
            Span::styled("↑/↓", Style::default().bold()),
            Span::from(" to select, "),
            Span::styled("Enter", Style::default().bold()),
            Span::from(" to start, "),
            Span::styled("Esc", Style::default().bold()),
            Span::from(" to go back"),
        ])]
    };

    let instructions_widget = Paragraph::new(instructions)
        .alignment(Alignment::Center)
        .block(Block::default());
    frame.render_widget(instructions_widget, chunks[2]);
}

fn render_instructions_screen(body_rect: Rect, _app: &mut App, frame: &mut Frame) {
    let instructions_text = vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            "📖 How to Use TITS",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("1. Select a timer duration from the main menu"),
        Line::from("2. Press Enter to start typing"),
        Line::from("3. Type the displayed text as quickly and accurately as possible"),
        Line::from("4. Green text = correct, Red text = incorrect"),
        Line::from("5. Use Backspace to correct mistakes"),
        Line::from("6. When time runs out, view your Words Per Minute score"),
        Line::from("7. Press Tab to restart or Esc to quit"),
        Line::from(""),
        Line::from(""),
        Line::from(vec![
            Span::from("Press "),
            Span::styled("Esc", Style::default().bold()),
            Span::from(" to go back to main menu"),
        ]),
    ];

    let instructions = Paragraph::new(instructions_text)
        .alignment(Alignment::Center)
        .block(Block::default());
    frame.render_widget(instructions, body_rect);
}

fn render_about_screen(body_rect: Rect, _app: &mut App, frame: &mut Frame) {
    let about_text = vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            "ℹ️  About TITS",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "████████╗██╗████████╗███████╗",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(vec![Span::styled(
            "╚══██╔══╝██║╚══██╔══╝██╔════╝",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ███████╗",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ╚════██║",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(vec![Span::styled(
            "   ██║   ██║   ██║   ███████║",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(vec![Span::styled(
            "   ╚═╝   ╚═╝   ╚═╝   ╚══════╝",
            Style::default().fg(Color::Cyan),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "(Touch) Typing In Terminal Space",
            Style::default().italic(),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled("Version: ", Style::default()), Span::from("0.0.2")]),
        Line::from(vec![
            Span::styled("Author: ", Style::default()),
            Span::from("stuckinforloop"),
        ]),
        Line::from(vec![
            Span::styled("GitHub: ", Style::default()),
            Span::styled(
                "github.com/stuckinforloop/tits",
                Style::default().fg(Color::Blue),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "A minimalist typing speed test for the terminal",
            Style::default().fg(Color::Gray),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::from("Press "),
            Span::styled("Esc", Style::default().bold()),
            Span::from(" to go back to main menu"),
        ]),
    ];

    let about = Paragraph::new(about_text)
        .alignment(Alignment::Center)
        .block(Block::default());
    frame.render_widget(about, body_rect);
}

pub fn render(body_rect: Rect, app: &mut App, frame: &mut Frame) {
    match app.screen {
        Screen::Start => {
            render_start_screen(body_rect, app, frame);
        }

        Screen::SetTimer => {
            render_set_timer_screen(body_rect, app, frame);
        }

        Screen::Instructions => {
            render_instructions_screen(body_rect, app, frame);
        }

        Screen::About => {
            render_about_screen(body_rect, app, frame);
        }

        Screen::Typing => {
            let title = if app.is_typing { "" } else { " Start Typing! " };
            let paragraph = get_paragraph(title, app.span_vec.clone());
            frame.render_widget(paragraph, body_rect);
        }

        Screen::Result => {
            let duration_minutes = app.timer_duration.to_seconds() as f64 / 60.0;
            let words_per_minute = ((app.key_count / 5.0) / duration_minutes).round() as usize;
            let paragraph = get_paragraph(
                " Your Score ",
                vec![
                    "Words Per Minute: ".into(),
                    Span::styled(
                        words_per_minute.to_string(),
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                ],
            )
            .alignment(Alignment::Center);
            frame.render_widget(paragraph, body_rect);
        }
    }
}
