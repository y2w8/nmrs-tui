use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    widgets::Paragraph,
};

use crate::{
    app::Focus,
    ui::{
        popup::{EapFields, Popups},
        tabs::Tabs,
    },
};

pub fn draw(f: &mut Frame, area: Rect, focus: &Focus) {
    let help_msg = match focus {
        Focus::Tab(Tabs::KnownNetworks) => {
            "k,  Up | j,  Down | 󱁐  or ↵  Dis/connect | d Forget | t Autoconnect | r Scan | ⇄ Nav"
        }
        Focus::Tab(Tabs::AvailableNetworks) => {
            "k,  Up | j,  Down | 󱁐  or ↵  Connect | r Scan | ⇄ Nav"
        }
        Focus::Tab(Tabs::Devices) => "r Scan | o Toggle Power | a Toggle Airplane | ⇄ Nav",
        Focus::Popup(Popups::Password(_, _)) => "↵  Apply | ⇄ Hide/Show password | 󱊷  Discard",
        Focus::Popup(Popups::Enterprise(eap)) => match eap.active_field {
            EapFields::Username => "↵  Next | 󱊷  Discard",
            EapFields::Password => "↵  Next | ⇄ Hide/Show password | 󱊷  Prev",
            EapFields::Method => "↵  Next | ←/→ Change | 󱊷  Prev",
            EapFields::Phase2 => "↵  Apply | ←/→ Change | 󱊷  Prev",
        },
    };

    f.render_widget(
        Paragraph::new(help_msg)
            .alignment(Alignment::Center)
            .style(Style::new().blue()),
        area,
    );
}
