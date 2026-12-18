//! The recording: the data bar under the graph and the event stream.
//!
//! The bar sums up what is recorded (time span and sample count), exports it to CSV and
//! deletes it after a confirmation. Its Graph | Events switch shows the event stream, the
//! latest samples as a table, in the graph's place.

use chrono::Local;
use iced::{
    widget::{button, column, container, pick_list, row, scrollable, text, tooltip},
    Alignment, Color, Element, Length,
};
use std::time::Duration;

use super::graph_panel::fmt_duration;
use crate::app::AppMessage;
use crate::data::DataLogger;
use crate::export::ExportMode;
use crate::i18n::t;
use crate::ui::DataBarState;

/// Samples the event stream lists, newest first.
const EVENT_ROWS: usize = 200;
const BAR_TEXT: f32 = 12.0;

/// Graph | Events: what the graph area shows. The active side is highlighted.
pub fn view_switch<'a>(show_events: bool) -> Element<'a, AppMessage> {
    let side = |label: String, active: bool, show: bool| {
        button(text(label).size(BAR_TEXT))
            .on_press(AppMessage::ShowEvents(show))
            .style(if active {
                button::primary
            } else {
                button::secondary
            })
            .padding([2, 8])
    };
    row![
        side(t!("data.view_graph").to_string(), !show_events, false),
        side(t!("data.view_events").to_string(), show_events, true),
    ]
    .spacing(1)
    .into()
}

/// The recording's summary, Export… with its CSV format, and Delete all….
/// `recording`: the app is connected, so new samples are coming in.
pub fn bar<'a>(
    data_logger: &'a DataLogger,
    state: DataBarState,
    recording: bool,
) -> Element<'a, AppMessage> {
    let stats = data_logger.get_statistics();
    let has_data = stats.total_measurements > 0;

    if state.confirm_delete {
        return row![
            text(t!("data.delete_confirm", count = stats.total_measurements).to_string())
                .size(BAR_TEXT),
            button(text(t!("btn.delete").to_string()).size(BAR_TEXT))
                .on_press(AppMessage::ClearData)
                .style(button::danger)
                .padding([2, 8]),
            button(text(t!("btn.cancel").to_string()).size(BAR_TEXT))
                .on_press(AppMessage::ClearDataCancel)
                .style(button::secondary)
                .padding([2, 8]),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into();
    }

    // ● red while samples are coming in, grey otherwise.
    let dot_color = if recording {
        Color::from_rgb(0.9, 0.25, 0.25)
    } else {
        Color::from_rgb(0.5, 0.5, 0.5)
    };
    // Duration and count in the bar; the clock times in its tooltip, to keep the bar short.
    let (summary, span) = match (stats.oldest_measurement, stats.newest_measurement) {
        (Some(oldest), Some(newest)) => (
            format!(
                "{} · {}",
                fmt_duration((newest - oldest).num_seconds()),
                t!("data.samples", count = stats.total_measurements),
            ),
            Some(format!(
                "{} – {}",
                oldest.with_timezone(&Local).format("%H:%M:%S"),
                newest.with_timezone(&Local).format("%H:%M:%S"),
            )),
        ),
        _ => (t!("label.no_data").to_string(), None),
    };
    let summary: Element<'a, AppMessage> = match span {
        Some(span) => hint(text(summary).size(BAR_TEXT), span),
        None => text(summary).size(BAR_TEXT).into(),
    };

    let format_pick = pick_list(
        ExportMode::ALL,
        Some(state.export_mode),
        AppMessage::ExportModeChanged,
    )
    .text_size(BAR_TEXT)
    .padding([2, 6]);
    let format_pick = hint(format_pick, t!("data.export_tooltip").to_string());

    // Nothing recorded: nothing to export or delete.
    let export = button(text(t!("data.export").to_string()).size(BAR_TEXT))
        .on_press_maybe(has_data.then_some(AppMessage::ExportCsv))
        .padding([2, 8]);
    let delete = button(text(t!("data.delete").to_string()).size(BAR_TEXT))
        .on_press_maybe(has_data.then_some(AppMessage::ClearDataRequest))
        .style(button::danger)
        .padding([2, 8]);
    let delete = hint(delete, t!("data.delete_tooltip").to_string());

    row![
        text("●").size(BAR_TEXT).color(dot_color),
        summary,
        format_pick,
        export,
        delete,
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

/// `content` with a tooltip above it.
fn hint<'a>(content: impl Into<Element<'a, AppMessage>>, tip: String) -> Element<'a, AppMessage> {
    tooltip(
        content,
        container(text(tip).size(BAR_TEXT))
            .padding(5)
            .style(container::rounded_box),
        tooltip::Position::Top,
    )
    .delay(Duration::from_millis(500))
    .into()
}

/// The event stream: the latest samples of all slots, newest first.
pub fn events(data_logger: &DataLogger) -> Element<'_, AppMessage> {
    let recent = data_logger.get_recent_measurements(EVENT_ROWS);
    if recent.is_empty() {
        return container(text(t!("label.no_data").to_string()))
            .center(Length::Fill)
            .into();
    }

    let cell = |s: String, width: f32| text(s).size(BAR_TEXT).width(Length::Fixed(width));
    let header = row![
        cell(t!("label.time").to_string(), 110.0),
        cell(t!("label.slot").to_string(), 60.0),
        cell(t!("label.voltage").to_string(), 80.0),
        cell(t!("label.current").to_string(), 80.0),
        cell(t!("data.state").to_string(), 120.0),
    ]
    .spacing(8);
    let rows = column(recent.iter().rev().map(|m| {
        row![
            cell(
                m.timestamp
                    .with_timezone(&Local)
                    .format("%H:%M:%S%.3f")
                    .to_string(),
                110.0
            ),
            cell(format!("{}", m.slot_id.0 + 1), 60.0),
            cell(format!("{:.3} V", m.voltage), 80.0),
            cell(
                m.current
                    .map_or_else(|| "—".to_string(), |ma| format!("{ma:.0} mA")),
                80.0
            ),
            cell(m.state.clone(), 120.0),
        ]
        .spacing(8)
        .into()
    }))
    .spacing(1);

    column![
        header,
        scrollable(rows).width(Length::Fill).height(Length::Fill),
    ]
    .spacing(4)
    .padding(5)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
