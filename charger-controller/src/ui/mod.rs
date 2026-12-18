pub mod message;
pub mod components;

use iced::{
    widget::{button, column, container, row, text, tooltip},
    Element, Length,
};
use std::time::{Duration, Instant};

use crate::app::{AppMessage, ConnectionStatus};
use crate::i18n::t;
use crate::slot::{Slot, SlotId, SlotState, TaskConfig};
use crate::data::DataLogger;

use components::{device_panel, slot_panel, graph_panel, data_panel};

/// Height of a slot card: header, readings and the button row.
const SLOT_CARD_HEIGHT: f32 = 216.0;
/// The same with room for a one- or two-line notice under the header.
const SLOT_CARD_HEIGHT_WITH_NOTICE: f32 = 240.0;

/// App state the data bar under the graph shows.
#[derive(Debug, Clone, Copy)]
pub struct DataBarState {
    /// The graph area shows the event stream instead of the graph.
    pub show_events: bool,
    /// Delete all… was pressed: the bar asks for confirmation.
    pub confirm_delete: bool,
    /// The CSV the Export button writes.
    pub export_mode: crate::export::ExportMode,
}

#[allow(clippy::too_many_arguments)]
pub fn main_view<'a>(
    device_names: Vec<String>,
    connected_name: Option<&'a str>,
    slots: &'a [Slot; 4],
    data_logger: &'a DataLogger,
    connection_status: &'a ConnectionStatus,
    selected_device: &'a Option<String>,
    slot_configs: &'a [Option<TaskConfig>; 4],
    configuring_slot: &'a Option<SlotId>,
    scanning: bool,
    selected_slot: Option<usize>,
    config_dialog_state: &'a Option<components::config_dialog::ConfigDialogState>,
    data_bar: DataBarState,
    profile_store: &'a crate::profiles::ProfileStore,
    buttons_locked: bool,
    slot_command_pending: &'a [Option<(Instant, SlotState)>; 4],
    slot_notices: &'a [Option<String>; 4],
    graph_options: graph_panel::GraphOptions<'a>,
) -> Element<'a, AppMessage> {
    // If config dialog is active, show it instead of the main view
    if let Some(state) = config_dialog_state {
        return components::config_dialog::view_config_dialog(state, profile_store);
    }

    // Device panel on top (connection controls + status)
    let device_section = device_panel::view(
        device_names,
        connected_name,
        connection_status,
        selected_device,
        scanning,
    );

    // Slots section with Auto/Smart/Stop buttons in the header row
    let slots_section = create_slots_section(slots, slot_configs, configuring_slot, connection_status, selected_slot, buttons_locked, slot_command_pending, slot_notices);

    // The graph (or the event stream) fills the rest; one bar under it holds the graph's
    // controls and the recording's summary, export and delete.
    let recording = matches!(connection_status, ConnectionStatus::Connected);
    let body = if data_bar.show_events {
        data_panel::events(data_logger)
    } else {
        graph_panel::chart(data_logger, selected_slot, graph_options)
    };
    let mut bar = row![data_panel::view_switch(data_bar.show_events)]
        .spacing(6)
        .align_y(iced::Alignment::Center);
    // The graph's controls only with the graph, set apart from the switch. While Clear or
    // Delete all… asks for confirmation, the bar shows only that question, which needs room.
    if !data_bar.show_events && !data_bar.confirm_delete {
        bar = bar
            .push(iced::widget::Space::new().width(Length::Fixed(16.0)))
            .push(graph_panel::controls(graph_options));
    }
    if !graph_options.confirm_clear {
        bar = bar
            .push(iced::widget::space::horizontal())
            .push(data_panel::bar(data_logger, data_bar, recording));
    }

    let bottom_section = container(column![body, bar].spacing(4))
        .style(container::bordered_box)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(5);

    let content = column![
        device_section,
        slots_section,
        bottom_section,
    ]
    .spacing(10)
    .padding(10);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

// Per-slot UI state is passed through as separate borrowed arrays, as in `main_view`.
#[allow(clippy::too_many_arguments)]
fn create_slots_section<'a>(
    slots: &'a [Slot; 4],
    slot_configs: &'a [Option<TaskConfig>; 4],
    configuring_slot: &'a Option<SlotId>,
    connection_status: &'a ConnectionStatus,
    selected_slot: Option<usize>,
    buttons_locked: bool,
    slot_command_pending: &'a [Option<(Instant, SlotState)>; 4],
    slot_notices: &'a [Option<String>; 4],
) -> Element<'a, AppMessage> {
    let is_connected = matches!(connection_status, ConnectionStatus::Connected);
    let buttons_enabled = is_connected && !buttons_locked;

    // Auto/SmartCharge/Stop All buttons aligned right
    let auto_button = if buttons_enabled {
        button(text(t!("btn.auto").to_string()).size(14))
            .on_press(AppMessage::SimpleAutoCharge)
            .padding([4, 10])
            .style(button::primary)
    } else {
        button(text(t!("btn.auto").to_string()).size(14)).padding([4, 10])
    };
    let auto_tooltip = tooltip(
        auto_button,
        container(text(t!("tooltip.auto").to_string()).size(12)).padding(5).style(container::rounded_box),
        tooltip::Position::Bottom,
    )
    .delay(Duration::from_millis(500));

    let smart_button = if buttons_enabled {
        button(text(t!("btn.smart_charge").to_string()).size(14))
            .on_press(AppMessage::SmartChargeAll)
            .padding([4, 10])
            .style(button::secondary)
    } else {
        button(text(t!("btn.smart_charge").to_string()).size(14)).padding([4, 10])
    };
    let smart_tooltip = tooltip(
        smart_button,
        container(text(t!("tooltip.smart_charge").to_string()).size(12)).padding(5).style(container::rounded_box),
        tooltip::Position::Bottom,
    )
    .delay(Duration::from_millis(500));

    // Stop stays available while reconnecting: it is queued and sent on reconnect.
    let can_stop = is_connected || matches!(connection_status, ConnectionStatus::Reconnecting(_));
    let stop_all_button = if can_stop {
        button(text(t!("btn.stop_all").to_string()).size(14))
            .on_press(AppMessage::StopAllSlots)
            .padding([4, 10])
            .style(button::danger)
    } else {
        button(text(t!("btn.stop_all").to_string()).size(14)).padding([4, 10])
    };
    let stop_all_tooltip = tooltip(
        stop_all_button,
        container(text(t!("tooltip.stop_all").to_string()).size(12)).padding(5).style(container::rounded_box),
        tooltip::Position::Bottom,
    )
    .delay(Duration::from_millis(500));

    let header_row = row![
        text(t!("label.charging_slots").to_string()).size(18),
        iced::widget::space::horizontal(),
        auto_tooltip,
        smart_tooltip,
        stop_all_tooltip,
    ]
    .spacing(5)
    .align_y(iced::Center);

    // All cards are equally tall: just the readings and the button, or room for a notice
    // line as soon as any slot shows one.
    let card_height = if slot_notices.iter().any(Option::is_some) {
        SLOT_CARD_HEIGHT_WITH_NOTICE
    } else {
        SLOT_CARD_HEIGHT
    };
    let slot_views: Vec<Element<AppMessage>> = slots
        .iter()
        .enumerate()
        .map(|(idx, slot)| {
            let config = slot_configs.get(idx).and_then(|c| c.as_ref());
            let is_configuring = configuring_slot.map(|id| id.0 == idx).unwrap_or(false);
            let is_selected = selected_slot == Some(idx);
            let cmd_pending = slot_command_pending[idx]
                .as_ref()
                .map(|(t, _)| t.elapsed().as_secs() < 10)
                .unwrap_or(false);
            let notice = slot_notices[idx].as_deref();
            slot_panel::view(slot, config, is_configuring, is_connected, is_selected, idx, cmd_pending, notice, card_height)
        })
        .collect();

    column![
        header_row,
        row(slot_views).spacing(10),
    ]
    .spacing(5)
    .into()
}