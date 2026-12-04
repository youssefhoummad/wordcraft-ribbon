use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::theme::ControlSize;
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::Text;
use craft::ui::menu::MenuItem;
use craft::ui::style::TypeRole;
use craft::ui::text::NumberField;

use super::common::menu_button;
use super::{Ui, WordApp, json};
use crate::colors::{Remember, Target};
use crate::table_pen::TableTool;
use crate::undo_marks::apply_edits;

/// The row height and column width a Cell Size field accepts, in points (0.02 to 22 inches).
const CELL_SIZE_RANGE: std::ops::RangeInclusive<f64> = 1.44..=1584.0;

/// Runs `add` in the group's own row: the one-line ribbon lays a group's buttons side by side, so what the classic
/// ribbon stacked in a column stands in the row.
fn flat<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    add(ui)
}

pub(super) fn table_design(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    let look = app.session.sel.focus.path.cell().and_then(|(tp, _, _)| app.session.doc.table(app.session.sel.focus.story, &tp).map(|t| t.props.look));
    if let Some(l) = look {
        // Row-major pairs, so Tab runs Header Row, First Column, Total Row, Last Column, Banded Rows, Banded Columns.
        let options = [
            ("Header Row", "headerRow", l.header_row),
            ("First Column", "firstColumn", l.first_column),
            ("Total Row", "totalRow", l.total_row),
            ("Last Column", "lastColumn", l.last_column),
            ("Banded Rows", "bandedRows", l.banded_rows),
            ("Banded Columns", "bandedColumns", l.banded_columns),
        ];
        row.group(RibbonGroup::new("tableStyleOptions", tl!("Table Style Options").to_string(), IconId::new("tableStyleOptions").into()).inline(), |ui| {
            for (label, key, value) in options {
                let out = Checkbox::new(Bind::given(value)).label(tl!(label).to_string()).show(ui);
                apply_edits(app, out.events, |app, v| {
                    let _ = app.run("table.look", json!({ key: v }));
                });
            }
        });
    }
    let current = look.and_then(|_| {
        let (tp, _, _) = app.session.sel.focus.path.cell()?;
        let id = app.session.doc.table(app.session.sel.focus.story, &tp)?.props.style.clone()?;
        app.session
            .doc
            .styles
            .get(&id)
            .filter(|st| st.kind == wordcraft_doc::StyleKind::Table)
            .map(wordcraft_engine::cmd::table_style::is_builtin_table_style)
    });
    let can_modify = current.is_some();
    // Built-in table styles can't be deleted.
    let can_delete = current == Some(false);
    row.group(RibbonGroup::new("tableStyles", tl!("Table Styles").to_string(), IconId::new("tableStyles").into()).inline(), |ui| {
        // The table-style previews stand in a drop-down, as Design's style sets: a gallery would make the tab tall.
        let gallery_name: String =
            if crate::i18n::current().code().starts_with("ar") { "أنماط الجدول".to_string() } else { tl!("Table Styles").to_string() };
        menu_button(
            ui,
            Button::new(gallery_name.clone()).icon(crate::icons::spec("styles")).tooltip(gallery_name.clone()).arrangement(Arrangement::Inline),
            gallery_name,
            None,
            |ui, _| super::galleries::table_styles(ui, app),
        );
        flat(ui, |ui| {
            let _ = menu_button(
                ui,
                Button::new(tl!("Styles").to_string()).icon(crate::icons::spec("styles")).arrangement(Arrangement::Inline),
                tl!("Styles").to_string(),
                Some("table.style"),
                |ui, _| {
                    MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "newTableStyle"})))
                        .label(tl!("New Table Style…").to_string())
                        .show(ui);
                    MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "modifyTableStyle"})))
                        .label(tl!("Modify Table Style…").to_string())
                        .enabled(can_modify)
                        .show(ui);
                    MenuItem::command(CommandRef::with_params("table.deleteStyle", json!({})))
                        .label(tl!("Delete Table Style").to_string())
                        .enabled(can_delete)
                        .show(ui);
                },
            );
        });
    });
    row.group(RibbonGroup::new("tableShading", tl!("Shading").to_string(), IconId::new("shading").into()).inline(), |ui| {
        let _ = crate::colors::shading_split(ui, app, tl!("Shading").to_string(), Target::cmd("table.shading").remember(Remember::Shading));
    });
    row.group(RibbonGroup::new("borders", tl!("Borders").to_string(), IconId::new("borders").into()).inline(), |ui| {
        let _ = menu_button(
            ui,
            Button::new(tl!("Borders").to_string()).icon(IconId::new("borders")).arrangement(Arrangement::Inline),
            tl!("Borders").to_string(),
            None,
            |ui, _| {
                for (label, kind) in [
                    ("All Borders", "all"),
                    ("Outside Borders", "outside"),
                    ("Inside Borders", "inside"),
                    ("No Border", "none"),
                    ("Top Border", "top"),
                    ("Bottom Border", "bottom"),
                ] {
                    MenuItem::command(CommandRef::with_params("table.borders", json!({"kind": kind}))).label(tl!(label).to_string()).show(ui);
                }
            },
        );
        Button::command(CommandRef::new("table.borderPainter"))
            .label(tl!("Border\nPainter").to_string().replace('\n', " ").to_string())
            .icon(IconId::new("borderPainter"))
            .arrangement(Arrangement::Inline)
            .show(ui);
    });
}

/// Table Layout › Cell Size: the caret cell's row height and column width. They show the size on the
/// page (a row without a set height shows the height its text gives it) and editing runs
/// `table.rowHeight` / `table.columnWidth`; a drag is one undo step.
fn cell_size_boxes(ui: &mut Ui, app: &mut WordApp) {
    let story = app.session.sel.focus.story;
    let Some((tp, r, c)) = app.session.sel.focus.path.cell() else { return };
    let Some(t) = app.session.doc.table(story, &tp) else { return };
    let row = t.rows.get(r).map(|x| x.props.clone()).unwrap_or_default();
    let stored_w = t.grid.get(t.grid_col(r, c)).copied();
    let laid = app.session.layout().pages.iter().flat_map(|pg| pg.items.iter()).find_map(|it| match it {
        wordcraft_layout::Placed::Cell { rect, table, row, cell, story: st, .. } if *table == tp && *row == r && *cell == c && *st == story => {
            Some(*rect)
        }
        _ => None,
    });
    // The row's own height: a vertically merged cell's box spans several rows, so take the
    // shortest box in this row.
    let row_h = app
        .session
        .layout()
        .pages
        .iter()
        .flat_map(|pg| pg.items.iter())
        .filter_map(|it| match it {
            wordcraft_layout::Placed::Cell { rect, table, row, story: st, .. } if *table == tp && *row == r && *st == story => Some(rect.h),
            _ => None,
        })
        .reduce(f32::min);
    let h0 = row.height.or(row_h).unwrap_or(0.0);
    let w0 = laid.map(|x| x.w).or(stored_w).unwrap_or(0.0);
    let exact = row.height_rule == wordcraft_doc::props::HeightRule::Exact;
    let (height_units, width_units) = (crate::options::lengths(app.session.units()), crate::options::lengths(app.session.units()));
    // As the old ribbon and Layout › Paragraph: a visible label beside each field, two decimals ("0.20"). The fields are
    // as tall as the small buttons, so their rows line up with Distribute Rows and Distribute Columns beside them.
    let caption = |label: &'static str| Text::new(tl!(label)).role(TypeRole::Caption);
    flat(ui, |ui| {
        caption("Height:").show(ui);
        let field = NumberField::length(tl!("Height:").to_string(), Bind::given(Some(f64::from(h0))), height_units).range(CELL_SIZE_RANGE);
        let out = field.fixed_decimals(2).size(ControlSize::Md).show(ui);
        apply_edits(app, out.edit.events, |app, v| {
            if let Some(h) = v {
                let _ = app.run("table.rowHeight", json!({"height": h, "rule": if exact { "exact" } else { "atLeast" }}));
            }
        });
        caption("Width:").show(ui);
        let field = NumberField::length(tl!("Width:").to_string(), Bind::given(Some(f64::from(w0))), width_units).range(CELL_SIZE_RANGE);
        let out = field.fixed_decimals(2).size(ControlSize::Md).show(ui);
        apply_edits(app, out.edit.events, |app, v| {
            if let Some(w) = v {
                let _ = app.run("table.columnWidth", json!({"width": w}));
            }
        });
    });
}

pub(super) fn table_layout(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("table", tl!("Table").to_string(), IconId::new("table").into()).inline(), |ui| {
        flat(ui, |ui| {
            let _ = menu_button(
                ui,
                Button::new(tl!("Select").to_string()).icon(IconId::new("selectTable")).arrangement(Arrangement::Inline),
                tl!("Select").to_string(),
                Some("table.selectTable"),
                |ui, _| {
                    for (label, id) in [
                        ("Select Cell", "table.selectCell"),
                        ("Select Column", "table.selectColumn"),
                        ("Select Row", "table.selectRow"),
                        ("Select Table", "table.selectTable"),
                    ] {
                        MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
                    }
                },
            );
            ToggleButton::command(CommandRef::new("table.viewGridlines"))
                .label(tl!("View Gridlines").to_string())
                .icon(IconId::new("gridlines"))
                .selected(app.session.view.table_gridlines)
                .arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.properties")).label(tl!("Properties").to_string()).icon(IconId::new("properties")).arrangement(Arrangement::Inline).show(ui);
        });
    });
    row.group(RibbonGroup::new("draw", tl!("Draw").to_string(), IconId::new("drawTable").into()).inline(), |ui| {
        ToggleButton::command(CommandRef::new("table.draw"))
            .label(tl!("Draw\nTable").to_string().replace('\n', " ").to_string())
            .icon(IconId::new("drawTable"))
            .arrangement(Arrangement::Inline)
            .selected(app.canvas.table_tool == Some(TableTool::Draw))
            .show(ui);
        ToggleButton::command(CommandRef::new("table.eraser"))
            .label(tl!("Eraser").to_string())
            .icon(IconId::new("wordcraft.eraser"))
            .arrangement(Arrangement::Inline)
            .selected(app.canvas.table_tool == Some(TableTool::Erase))
            .show(ui);
    });
    row.group(RibbonGroup::new("rowsColumns", tl!("Rows & Columns").to_string(), IconId::new("insertAbove").into()).inline(), |ui| {
        for (label, id) in [
            ("Delete Cells", "table.deleteCells"),
            ("Delete Columns", "table.deleteColumn"),
            ("Delete Rows", "table.deleteRow"),
            ("Delete Table", "table.deleteTable"),
        ] {
            Button::command(CommandRef::new(id)).label(tl!(label).to_string()).icon(IconId::new("deleteTable")).arrangement(Arrangement::Inline).show(ui);
        }
        Button::command(CommandRef::new("table.insertRowAbove"))
            .label(tl!("Insert\nAbove").to_string().replace('\n', " ").to_string())
            .icon(IconId::new("insertAbove"))
            .arrangement(Arrangement::Inline)
            .show(ui);
        flat(ui, |ui| {
            Button::command(CommandRef::new("table.insertRowBelow")).label(tl!("Insert Below").to_string()).icon(IconId::new("insertBelow")).arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.insertColumnLeft")).label(tl!("Insert Left").to_string()).icon(IconId::new("insertLeft")).arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.insertColumnRight"))
                .label(tl!("Insert Right").to_string())
                .icon(IconId::new("insertRight"))
                .arrangement(Arrangement::Inline).show(ui);
        });
    });
    row.group(RibbonGroup::new("merge", tl!("Merge").to_string(), IconId::new("merge").into()).inline(), |ui| {
        flat(ui, |ui| {
            Button::command(CommandRef::new("table.merge")).label(tl!("Merge Cells").to_string()).icon(IconId::new("merge")).arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.split")).label(tl!("Split Cells").to_string()).icon(IconId::new("splitCells")).arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.splitTable")).label(tl!("Split Table").to_string()).icon(IconId::new("splitTable")).arrangement(Arrangement::Inline).show(ui);
        });
    });
    row.group(RibbonGroup::new("cellSize", tl!("Cell Size").to_string(), IconId::new("autofit").into()).inline(), |ui| {
        let face = Button::new(tl!("AutoFit").to_string()).icon(IconId::new("autofit")).arrangement(Arrangement::Inline);
        let _ = menu_button(ui, face, tl!("AutoFit").to_string(), Some("table.autofit"), |ui, _| {
            for (label, mode) in [("AutoFit Contents", "contents"), ("AutoFit Window", "window"), ("Fixed Column Width", "fixed")] {
                MenuItem::command(CommandRef::with_params("table.autofit", json!({"mode": mode}))).label(tl!(label).to_string()).show(ui);
            }
        });
        cell_size_boxes(ui, app);
        flat(ui, |ui| {
            Button::command(CommandRef::new("table.distributeRows"))
                .label(tl!("Distribute Rows").to_string())
                .icon(IconId::new("distributeRows"))
                .arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.distributeColumns"))
                .label(tl!("Distribute Columns").to_string())
                .icon(IconId::new("distributeCols"))
                .arrangement(Arrangement::Inline).show(ui);
        });
    });
    row.group(RibbonGroup::new("alignment", tl!("Alignment").to_string(), IconId::new("cellAlign").into()).inline(), |ui| {
        let align_name: String = if crate::i18n::current().code().starts_with("ar") { "محاذاة الخلية".to_string() } else { tl!("Cell Alignment").to_string() };
        menu_button(
            ui,
            Button::new(align_name.clone()).icon(IconId::new("cellAlign")).tooltip(align_name.clone()).arrangement(Arrangement::Inline),
            align_name,
            None,
            |ui, _| {
                for (v, tip) in [
                    ("topLeft", "Align Top Left"),
                    ("topCenter", "Align Top Center"),
                    ("topRight", "Align Top Right"),
                    ("centerLeft", "Align Center Left"),
                    ("center", "Align Center"),
                    ("centerRight", "Align Center Right"),
                    ("bottomLeft", "Align Bottom Left"),
                    ("bottomCenter", "Align Bottom Center"),
                    ("bottomRight", "Align Bottom Right"),
                ] {
                    MenuItem::command(CommandRef::with_params("table.cellAlign", json!({"value": v}))).label(tl!(tip).to_string()).show(ui);
                }
            },
        );
        Button::command(CommandRef::new("table.textDirection"))
            .label(tl!("Text\nDirection").to_string().replace('\n', " ").to_string())
            .icon(crate::icons::spec("textDirection"))
            .arrangement(Arrangement::Inline)
            .show(ui);
        Button::command(CommandRef::new("table.cellMargins"))
            .label(tl!("Cell\nMargins").to_string().replace('\n', " ").to_string())
            .icon(IconId::new("cellMargins"))
            .arrangement(Arrangement::Inline)
            .show(ui);
    });
    row.group(RibbonGroup::new("data", tl!("Data").to_string(), crate::icons::spec("sort")).inline(), |ui| {
        Button::command(CommandRef::new("table.sort"))
            .label(tl!("Sort").to_string())
            .icon(crate::icons::spec("sort"))
            .arrangement(Arrangement::Inline)
            .show(ui);
        flat(ui, |ui| {
            Button::command(CommandRef::new("table.repeatHeader"))
                .label(tl!("Repeat Header Rows").to_string())
                .icon(IconId::new("repeatHeader"))
                .arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.toText")).label(tl!("Convert to Text").to_string()).icon(IconId::new("toText")).arrangement(Arrangement::Inline).show(ui);
            Button::command(CommandRef::new("table.formula")).label(tl!("Formula").to_string()).icon(crate::icons::spec("formula")).arrangement(Arrangement::Inline).show(ui);
        });
    });
}
