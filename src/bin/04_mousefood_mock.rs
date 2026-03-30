//! おまけ: Mousefood + embedded-graphics の MockDisplay で 1 フレーム描画
//!
//! ターミナル（crossterm）ではなく、フレームバッファ向けバックエンドです。
//! `ratatui::init` は使わず `Terminal::new(EmbeddedBackend::…)` で構築します。

use color_eyre::Result;
use mousefood::embedded_graphics::{mock_display::MockDisplay, pixelcolor::Rgb888};
use mousefood::prelude::*;
use ratatui::widgets::{Block, Paragraph};
use ratatui::{Frame, Terminal};

fn main() -> Result<()> {
    color_eyre::install()?;
    // 実機では ILI9341 等のディスプレイドライバに差し替えます（ハードなしでは MockDisplay）
    let mut display = MockDisplay::<Rgb888>::new();

    let backend = EmbeddedBackend::new(&mut display, EmbeddedBackendConfig::default());
    let mut terminal = Terminal::new(backend)?;

    terminal.draw(render)?;
    Ok(())
}

fn render(frame: &mut Frame) {
    let block = Block::bordered().title("Mousefood (MockDisplay)");
    let paragraph = Paragraph::new(
        "組み込み向けバックエンドの例です。\nターミナルではなくピクセルバッファに描画します。",
    )
    .block(block);
    frame.render_widget(paragraph, frame.area());
}
