//! Single-row Home commands, followed by the existing groups as dropdowns.
use craft::keymap::CommandRef;
use craft::menu::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use serde_json::{Value, json};
use super::{WordApp, common::menu_button};

/// Thin vertical divider between clusters of icons, as in the reference ribbon.
fn divider(ui: &mut egui::Ui) {
    ui.add(egui::Separator::default().vertical().spacing(8.0));
}

pub(super) fn home(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    let st = wordcraft_engine::cmd::format::cached_state(&app.session);
    row.group(RibbonGroup::new("quick-format", tl!("Font").to_string(), crate::icons::spec("fonts")).inline(), |ui| {
        let face = Button::new(tl!("Paste").to_string()).icon(crate::icons::spec("paste"));
        menu_button(ui, face, tl!("Paste").to_string(), Some("edit.paste"), |ui, _| {
            for (label, id) in [("Paste", "edit.paste"), ("Keep Text Only", "edit.pasteText"), ("Paste Special…", "edit.pasteSpecial")] {
                craft::ui::menu::MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
        });
        for (name, label, id) in [("cut", "Cut", "edit.cut"), ("copy", "Copy", "edit.copy"), ("painter", "Format Painter", "edit.formatPainter")] {
            IconButton::command(crate::icons::spec(name), CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
        }
        divider(ui);
        let mut family = st.get("font").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(f) = crate::widgets::font_box(ui, app, tl!("Font").to_string(), &mut family).picked {
            let _ = app.run("format.font", json!({"name": f}));
        }
        let mut size = st.get("size").and_then(Value::as_f64).map(super::home::format_font_size).unwrap_or_default();
        let out = craft::ui::pickers::ComboBox::new(tl!("Font Size").to_string(), Bind::bound(&mut size), super::home::font_size_entries()).show(ui);
        if let Some(v) = out.edit.events.committed() && let Ok(x) = v.trim().parse::<f64>() {
            let _ = app.run("format.size", json!({"size": x}));
        }
        for (name, label, id) in [("grow", "Increase Font Size", "format.growFont"), ("shrink", "Decrease Font Size", "format.shrinkFont")] {
            IconButton::command(crate::icons::spec(name), CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
        }
        divider(ui);
        for (name, label, id, key) in [("bold", "Bold", "format.bold", "bold"), ("italic", "Italic", "format.italic", "italic"), ("underline", "Underline", "format.underline", "underline"), ("strike", "Strikethrough", "format.strikethrough", "strike")] {
            ToggleButton::command(CommandRef::new(id)).icon(crate::icons::spec(name)).icon_only().selected(st.get(key).and_then(Value::as_bool).unwrap_or(false)).tooltip(tl!(label).to_string()).show(ui);
        }
        divider(ui);
        crate::colors::highlight_split(ui, app, tl!("Text Highlight Color"));
        crate::colors::font_color_split(ui, app, tl!("Font Color"), crate::colors::Target::cmd("format.color").remember(crate::colors::Remember::FontColor));
        divider(ui);
        for (name, label, id) in [("bullets", "Bullets", "para.bullets"), ("numbering", "Numbering", "para.numbering"), ("outdent", "Decrease Indent", "para.outdent"), ("indent", "Increase Indent", "para.indent"), ("alignLeft", "Align Left", "para.alignLeft"), ("alignCenter", "Center", "para.alignCenter"), ("alignRight", "Align Right", "para.alignRight"), ("justify", "Justify", "para.justify")] {
            IconButton::command(crate::icons::spec(name), CommandRef::new(id)).label(tl!(label).to_string()).tooltip(tl!(label).to_string()).show(ui);
        }
    });
    // Every less-common control remains available through its original labelled group.
    super::home::home(row, app);
}
