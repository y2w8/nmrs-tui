use nmrs::Network;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::Paragraph,
};

use crate::ui::{
    input::Input,
    popup::{self, PopupConfig},
};

pub fn draw(
    f: &mut Frame,
    config: &PopupConfig,
    input: &Input,
    network: &Network,
) -> anyhow::Result<()> {
    let rect = popup::draw_frame(f, config, "Enter the password for ", &network.ssid);
    if rect.height < 5 || rect.width < 6 {
        anyhow::bail!(
            "Window is too small to display popup ({}x{})",
            rect.width,
            rect.height
        );
    }
    let input_area = Rect::new(rect.x + 1, rect.y + 3, rect.width.saturating_sub(2), 1);

    let input_chunks = Layout::horizontal([
        Constraint::Min(0),    // Password input
        Constraint::Length(4), // eye icon
    ])
    .split(input_area);

    let (raw, icon) = if input.hidden {
        ("*".repeat(input.value.chars().count()), " 󰈉  ")
    } else {
        (input.value.clone(), " 󰈈   ")
    };
    let password = popup::scroll_tail(&raw, input_chunks[0].width);

    f.render_widget(
        Paragraph::new(password).style(Style::new().on_dark_gray()),
        input_chunks[0],
    );
    f.render_widget(
        Paragraph::new(icon).style(Style::new().green()),
        input_chunks[1],
    );
    popup::set_input_cursor(f, input_chunks[0], input.cx);
    Ok(())
}
