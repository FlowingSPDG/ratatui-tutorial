//! Block と Paragraph、レイアウト（上下分割）の例
//!
//! `Layout` と `Constraint` で領域を分割し、ウィジェットを配置します。

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{DefaultTerminal, Frame};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                break;
            }
        }
    }
    Ok(())
}

fn render(frame: &mut Frame) {
    let [top, bottom] = Layout::vertical([Constraint::Length(3), Constraint::Min(0)])
        .areas(frame.area());

    let header = Paragraph::new("上: ヘッダー領域").block(
        Block::default()
            .borders(Borders::ALL)
            .title("02_layout"),
    );
    frame.render_widget(header, top);

    let body = Paragraph::new(
        "下: メイン領域\n\nレイアウトは Constraint で高さ・幅の比率を指定します。\n\nq または Esc で終了",
    )
    .block(Block::default().borders(Borders::ALL).title("本文"));
    frame.render_widget(body, bottom);
}
