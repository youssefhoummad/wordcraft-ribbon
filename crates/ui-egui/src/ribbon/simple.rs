//! Single-row Home: quick formatting, Styles, Paragraph Tools and Editing inline in the row, the
//! commands the row has no room for under one "…" menu (so the menu never repeats the row).
use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Button, IconButton, SplitButton, SplitMenu, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::display::Divider;
use craft::ui::menu::{Menu, MenuItem};
use serde_json::{Value, json};
use wordcraft_doc::props::Align;

use super::home as classic;
use super::{WordApp, common::menu_button};

/// Thin vertical divider between clusters of icons, as in the reference ribbon.
fn divider(ui: &mut egui::Ui) {
    ui.add(egui::Separator::default().vertical().spacing(8.0));
}

/// The "…" button's name: Word's own name for the overflow button ("أوامر إضافية" in Arabic Word).
fn more_commands_label() -> String {
    if crate::i18n::current().code() == "ar" { "أوامر إضافية".to_string() } else { tl!("More Commands").to_string() }
}


/// One cluster of the Home row (the controls between two dividers).
fn section(ui: &mut egui::Ui, app: &mut WordApp, i: usize) {
    let st = wordcraft_engine::cmd::format::cached_state(&app.session);
    match i {
        0 => {
            let face = Button::new(tl!("Paste").to_string()).icon(crate::icons::spec("paste"));
            menu_button(ui, face, tl!("Paste").to_string(), Some("edit.paste"), |ui, _| {
                for (label, id) in [("Paste", "edit.paste"), ("Keep Text Only", "edit.pasteText"), ("Paste Special…", "edit.pasteSpecial")] {
                    MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
                }
            });
            for (name, label, id) in [("cut", "Cut", "edit.cut"), ("copy", "Copy", "edit.copy"), ("painter", "Format Painter", "edit.formatPainter")] {
                IconButton::command(crate::icons::spec(name), CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
        }
        1 => {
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
        }
        2 => {
            for (name, label, id, key) in [("bold", "Bold", "format.bold", "bold"), ("italic", "Italic", "format.italic", "italic"), ("underline", "Underline", "format.underline", "underline"), ("strike", "Strikethrough", "format.strikethrough", "strike")] {
                ToggleButton::command(CommandRef::new(id)).icon(crate::icons::spec(name)).icon_only().selected(st.get(key).and_then(Value::as_bool).unwrap_or(false)).tooltip(tl!(label).to_string()).show(ui);
            }
            IconButton::command(crate::icons::spec("clear"), CommandRef::new("format.clear"))
                .label(tl!("Clear All Formatting").to_string())
                .tooltip(tl!("Clear All Formatting").to_string())
                .show(ui);
        }
        3 => {
            crate::colors::highlight_split(ui, app, tl!("Text Highlight Color"));
            crate::colors::font_color_split(ui, app, tl!("Font Color"), crate::colors::Target::cmd("format.color").remember(crate::colors::Remember::FontColor));
            // Borders: its own button beside the font colour.
            SplitButton::<String>::command(
                CommandRef::new("para.borders"),
                SplitMenu::Body(Box::new(|ui, _| classic::borders_menu(ui))),
            )
            .icon(crate::icons::spec("borders"))
            .tooltip(tl!("Borders").to_string())
            .show(ui);
        }
        4 => {
            // Bullets and Numbering as split buttons: the face toggles, the arrow changes the list's look.
            let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| wordcraft_engine::cmd::para::selection_para(&app.session));
            let lists = wordcraft_engine::cmd::para::list_buttons(&app.session.doc, rp.as_ref().and_then(|r| r.numbering));
            SplitButton::<String>::command(
                CommandRef::with_params("para.bullets", json!({})),
                SplitMenu::Body(Box::new(|ui, cx| classic::bullets_menu(ui, cx, app))),
            )
            .icon(IconId::new("bullets"))
            .selected(lists.bullets)
            .tooltip(tl!("Bullets").to_string())
            .show(ui);
            SplitButton::<String>::command(
                CommandRef::with_params("para.numbering", json!({})),
                SplitMenu::Body(Box::new(|ui, _| classic::numbering_menu(ui))),
            )
            .icon(crate::icons::spec("numbering"))
            .selected(lists.numbering)
            .tooltip(tl!("Numbering").to_string())
            .show(ui);
            // Multilevel List right beside them, as a split button of its own.
            SplitButton::<String>::command(
                CommandRef::with_params("para.multilevel", json!({})),
                SplitMenu::Body(Box::new(|ui, _| classic::multilevel_menu(ui))),
            )
            .icon(IconId::new("multilevel"))
            .selected(lists.multilevel)
            .tooltip(tl!("Multilevel List").to_string())
            .show(ui);
            for (name, label, id) in [("outdent", "Decrease Indent", "para.outdent"), ("indent", "Increase Indent", "para.indent")] {
                IconButton::command(crate::icons::spec(name), CommandRef::new(id)).label(tl!(label).to_string()).tooltip(tl!(label).to_string()).show(ui);
            }
            // Alignment: one button showing the current alignment, its arrow opens Left, Center, Right and Justify.
            let para = app.session.doc.para_at(&app.session.sel.focus).map(|_| wordcraft_engine::cmd::para::selection_para(&app.session));
            let (align, rtl) = para.as_ref().map_or((Align::Left, false), |r| (r.align.visual(r.bidi), r.bidi));
            let align_icon = match align {
                Align::Center => "alignCenter",
                Align::Right => "alignRight",
                Align::Justify => "justify",
                _ => "alignLeft",
            };
            let face = Button::new(tl!("Align Left").to_string()).icon(crate::icons::spec(align_icon)).tooltip(tl!("Align").to_string());
            menu_button(ui, face, tl!("Align").to_string(), None, |ui, _| {
                for (label, id) in [("Align Left", "para.alignLeft"), ("Center", "para.alignCenter"), ("Align Right", "para.alignRight"), ("Justify", "para.justify")] {
                    MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
                }
            });
            // Line and Paragraph Spacing.
            let face = Button::new(tl!("Line and Paragraph Spacing").to_string()).icon(crate::icons::spec("lineSpacing")).tooltip(tl!("Line and Paragraph Spacing").to_string());
            menu_button(ui, face, tl!("Line and Paragraph Spacing").to_string(), None, |ui, _| classic::line_spacing_menu(ui));
            // Text direction: one click switches the paragraph between right-to-left and left-to-right.
            let (dir_icon, dir_id, dir_tip) = if rtl {
                ("textLtr", "para.ltr", "Left-to-Right Text Direction")
            } else {
                ("textRtl", "para.rtl", "Right-to-Left Text Direction")
            };
            IconButton::command(crate::icons::spec(dir_icon), CommandRef::new(dir_id)).label(tl!(dir_tip).to_string()).tooltip(tl!(dir_tip).to_string()).show(ui);
        }
        5 => {
            // Styles: a bounded drop-down of the style rows, open until a style is picked.
            let face = Button::new(tl!("Styles").to_string()).icon(crate::icons::spec("styles")).tooltip(tl!("Styles").to_string());
            menu_button(ui, face, tl!("Styles").to_string(), Some("styles.pane"), |ui, cx| {
                super::galleries::styles_menu(ui, cx, app, st.get("style").and_then(Value::as_str));
            });
            // Paragraph Tools: one click opens its commands.
            let label = classic::paragraph_tools_label();
            let face = Button::new(label.clone()).icon(crate::icons::spec("pilcrow")).tooltip(label.clone());
            menu_button(ui, face, label, None, |ui, _| classic::paragraph_tools_menu(ui));
        }
        6 => {
            let face = Button::new(tl!("Find").to_string()).icon(IconId::new("find")).tooltip(tl!("Find").to_string());
            menu_button(ui, face, tl!("Find").to_string(), Some("edit.find"), |ui, _| {
                // As in Word: Find searches in the Navigation pane; Advanced Find is the dialog (#712).
                for (label, id, params) in [
                    ("Find", "edit.find", json!({})),
                    ("Advanced Find…", "edit.advancedFind", json!({})),
                    ("Go To…", "ui.dialog", json!({"name": "goto"})),
                ] {
                    MenuItem::command(CommandRef::with_params(id, params)).label(tl!(label).to_string()).show(ui);
                }
            });
            IconButton::command(crate::icons::spec("replace"), CommandRef::with_params("ui.dialog", json!({"name": "replace"})))
                .label(tl!("Replace").to_string())
                .tooltip(tl!("Replace").to_string())
                .show(ui);
            let face = Button::new(tl!("Select").to_string()).icon(IconId::new("select")).tooltip(tl!("Select").to_string());
            menu_button(ui, face, tl!("Select").to_string(), Some("select.all"), |ui, _| {
                for (label, id) in [("Select All", "select.all"), ("Select Paragraph", "select.paragraph"), ("Select Sentence", "select.sentence")] {
                    MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
                }
            });
        }
        7 => {
            IconButton::command(IconId::new("dictate"), CommandRef::new("tools.dictate"))
                .label(tl!("Dictate").to_string())
                .tooltip(tl!("Dictate").to_string())
                .show(ui);
            IconButton::command(crate::icons::spec("editor"), CommandRef::new("review.spelling"))
                .label(tl!("Editor").to_string())
                .tooltip(tl!("Editor").to_string())
                .show(ui);
        }
        _ => {}
    }
}

const SECTIONS: usize = 8;

/// How wide a cluster stood the last time it was drawn, kept so the next pass can tell what fits.
fn width_of(ctx: &egui::Context, i: usize) -> Option<f32> {
    ctx.memory(|m| m.data.get_temp::<f32>(egui::Id::new(("home-section", i))))
}

pub(super) fn home(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("quick-format", tl!("Home").to_string(), crate::icons::spec("fonts")).inline().pinned(), |ui| {
        // Clusters that do not fit the window go, one after another from the end, into the "More Commands" menu.
        let avail = super::ribbon_width() - 220.0;
        let mut used = 0.0_f32;
        let mut over: Vec<usize> = Vec::new();
        for i in 0..SECTIONS {
            let known = width_of(ui.ctx(), i);
            if over.is_empty() && known.is_none_or(|w| used + w <= avail) {
                let before = ui.min_rect().width();
                section(ui, app, i);
                divider(ui);
                let w = ui.min_rect().width() - before;
                ui.ctx().memory_mut(|m| m.data.insert_temp(egui::Id::new(("home-section", i)), w));
                used += w;
            } else {
                over.push(i);
            }
        }
        // The commands the single row has no room for. Nothing here repeats a button of the row.
        let face = Button::new(more_commands_label()).icon(crate::icons::spec("more")).tooltip(more_commands_label());
        menu_button(ui, face, more_commands_label(), None, |ui, cx| {
            for &i in &over {
                ui.horizontal(|ui| section(ui, app, i));
                Divider::horizontal().show(ui);
            }
            Menu::submenu_row(ui, tl!("Change Case").to_string(), |ui, _| classic::change_case_menu(ui));
            Menu::submenu_row(ui, tl!("Text Effects and Typography").to_string(), |ui, cx| classic::text_effects_menu(ui, cx, app));
            for (label, id) in [
                ("Subscript", "format.subscript"),
                ("Superscript", "format.superscript"),
                ("Character Border", "format.border"),
                ("Enclose Characters", "format.enclose"),
                ("Phonetic Guide", "format.phonetic"),
            ] {
                MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
            Divider::horizontal().show(ui);
            for (label, id) in [
                ("Sort", "para.sort"),
                ("Show/Hide ¶", "view.marks"),
            ] {
                MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
        });
    });
}
