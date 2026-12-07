//! The ribbon's right-click menu rows: Quick Access Toolbar membership and the two Customize dialogs.

use craft::keymap::CommandRef;
use craft::menu::RibbonMenuRequest;
use craft::ui::contract::{Props as _, Show as _};
use craft::ui::display::Divider;
use craft::ui::menu::MenuItem;
use craft::ui::runtime::item_gate;
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;

/// Where a right-clicked drop-down button leaves the command it stands for, for the ribbon's context menu.
pub(crate) fn qat_target_id() -> egui::Id {
    egui::Id::new("ribbon-qat-target")
}

/// One row bound to the command `id` run with `params`, labelled `label`.
fn row(ui: &mut Ui, label: &str, id: &str, params: Value) {
    MenuItem::command(CommandRef::with_params(id, params)).label(label.to_string()).show(ui);
}

/// The rows of a ribbon control's context menu: put its command on (or take it off) the Quick Access Toolbar, then the
/// customize rows (#379). `qat` holds the toolbar's command ids and `qat_shown` whether the toolbar is visible. A
/// request with no command gets the customize rows alone.
pub(crate) fn rows(ui: &mut Ui, req: &RibbonMenuRequest, qat: &[String], qat_shown: bool) {
    // A drop-down button has no bound command; its own right click left the command it stands for (`menu_button`).
    let named: Option<String> = req.command.as_ref().map(|c| c.id.as_str().to_string()).or_else(|| ui.ctx().data(|d| d.get_temp::<String>(qat_target_id())));
    if let Some(id) = named.as_deref() {
        if qat.iter().any(|q| q == id) {
            row(ui, tl!("Remove from Quick Access Toolbar"), "tools.customizeRibbon", json!({"qatRemove": id}));
        } else {
            row(ui, tl!("Add to Quick Access Toolbar"), "tools.customizeRibbon", json!({"qatAdd": id}));
        }
        Divider::horizontal().show(ui);
    }
    hide_rows(ui);
    customize_rows(ui, qat_shown);
}

/// The wording of a row of the ribbon's own customizing: Arabic in the Arabic interface, else English.
fn words(english: &'static str, arabic: &'static str) -> &'static str {
    if crate::i18n::current().code().starts_with("ar") { arabic } else { english }
}

/// Hide from the Ribbon (an item of the row) or Show in the Ribbon (an item in the "..." popover), and Reset the Ribbon
/// while any item is hidden. The item is the one the right click named (`item_gate::menu_target`).
fn hide_rows(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let target = item_gate::menu_target(&ctx);
    eprintln!("RIBDBG hide_rows target={:?}", target.map(|t| (t.group, t.index, t.popup)));
    let any = !item_gate::hidden_items(&ctx).is_empty();
    if target.is_none_or(|t| t.popup) && !any {
        return;
    }
    if let Some(t) = target {
        if !t.popup && MenuItem::new(words("Hide from the Ribbon", "إخفاء من الشريط")).show(ui).ran {
            eprintln!("RIBDBG hide ran group={} index={}", t.group, t.index);
            item_gate::set_item_hidden(&ctx, t.group, t.index, true);
        }
    }
    if any && MenuItem::new(words("Reset the Ribbon", "إعادة ضبط الشريط")).show(ui).ran {
        item_gate::reset_hidden_items(&ctx);
    }
    Divider::horizontal().show(ui);
}

/// The rows of a command's context menu from the app's state: the title bar's Quick Access Toolbar uses it.
pub(crate) fn command_menu(ui: &mut Ui, app: &mut WordApp, req: &RibbonMenuRequest) {
    let qat: Vec<String> = app.session.ribbon.qat().into_iter().map(str::to_string).collect();
    rows(ui, req, &qat, app.ui.quick_access_toolbar);
}

fn customize_rows(ui: &mut Ui, qat_shown: bool) {
    if !qat_shown {
        row(ui, tl!("Show Quick Access Toolbar"), "ui.quickAccessToolbar", json!({"value": true}));
    }
    row(ui, tl!("Customize the Ribbon…"), "ui.dialog", json!({"name": "customizeRibbon"}));
    row(ui, tl!("Customize Quick Access Toolbar…"), "ui.dialog", json!({"name": "customizeQuickAccess"}));
}

/// The saved key of a hidden item: its group's stable key and its number in the group.
pub(crate) fn hidden_key(item: item_gate::HiddenItem) -> String {
    format!("{}:{}", item.0, item.1)
}

/// The hidden item a saved key names; `None` for a key that is not one.
pub(crate) fn hidden_item(key: &str) -> Option<item_gate::HiddenItem> {
    let (group, index) = key.split_once(':')?;
    Some((group.parse().ok()?, index.parse().ok()?))
}

/// Keeps the saved choice of hidden items and the ribbon's in step: the saved one gives the ribbon its items at the
/// start, and a Hide, Show or Reset in the ribbon is written back to it, for the preferences to save.
pub(crate) fn sync_hidden(app: &mut WordApp, ctx: &egui::Context) {
    item_gate::set_labels(
        ctx,
        item_gate::Labels { show: words("Show in the Ribbon", "إظهار في الشريط").to_string(), reset: words("Reset the Ribbon", "إعادة ضبط الشريط").to_string() },
    );
    // What the two sides held at the last sync: a saved list that changed since (the settings load after the first
    // frame) goes to the ribbon; a ribbon that changed goes to the saved list.
    let synced_id = egui::Id::new("ribbon-hidden-synced");
    let synced: Option<Vec<String>> = ctx.data(|d| d.get_temp(synced_id));
    let mut saved = app.ui.ribbon_hidden.clone();
    saved.sort();
    {
        let dbg = egui::Id::new(("dbg-sync", saved.clone()));
        if ctx.data(|d| d.get_temp::<bool>(dbg)).is_none() {
            ctx.data_mut(|d| d.insert_temp(dbg, true));
            eprintln!("RIBDBG sync saved={:?} synced={:?} set={}", saved, synced, item_gate::hidden_items_set(ctx));
        }
    }
    if !item_gate::hidden_items_set(ctx) || synced.as_ref().is_none_or(|s| *s != saved) {
        item_gate::set_hidden_items(ctx, app.ui.ribbon_hidden.iter().filter_map(|k| hidden_item(k)).collect());
        ctx.data_mut(|d| d.insert_temp(synced_id, saved));
        return;
    }
    let mut now: Vec<String> = item_gate::hidden_items(ctx).into_iter().map(hidden_key).collect();
    now.sort();
    now.dedup();
    if now != saved {
        app.ui.ribbon_hidden = now.clone();
        ctx.data_mut(|d| d.insert_temp(synced_id, now));
    }
}
