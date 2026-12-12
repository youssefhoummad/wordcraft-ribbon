//! WordCraft's icon set: SVG documents on a 20×20 view box, registered as the app icon set beside
//! the framework's catalog, plus the Insert › Icons library glyph.

use std::borrow::Cow;

use craft::behavior::IconId;
mod glyphs;

use craft::ui::primitives::{AppIcons, Glyph, IconSpec, register_app_icons};
use craft::ui::style::UiTokens;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

/// One row per file in `crates/ui-egui/icons/`, in sorted order: the icon's name and its document.
///
/// The names come from the exporter's file names, so a reader names an icon exactly as its file does.
static WORDCRAFT_ICONS_TABLE: &[(&str, &[u8])] = &[
    ("accept", include_bytes!("../icons/microsoft/checkmark_20_regular.svg")),
    ("accessibility", include_bytes!("../icons/microsoft/accessibility_20_regular.svg")),
    ("addNote", include_bytes!("../icons/addNote.svg")),
    ("addPen", include_bytes!("../icons/microsoft/pen_20_regular.svg")),
    ("addShape", include_bytes!("../icons/addShape.svg")),
    ("addText", include_bytes!("../icons/microsoft/text_add_20_regular.svg")),
    ("addins", include_bytes!("../icons/addins.svg")),
    ("addressBlock", include_bytes!("../icons/addressBlock.svg")),
    ("align", include_bytes!("../icons/align.svg")),
    ("alignCenter", include_bytes!("../icons/microsoft/text_align_center_20_regular.svg")),
    ("alignLeft", include_bytes!("../icons/microsoft/text_align_left_20_regular.svg")),
    ("alignRight", include_bytes!("../icons/microsoft/text_align_right_20_regular.svg")),
    ("alignText", include_bytes!("../icons/microsoft/text_align_left_20_regular.svg")),
    ("altText", include_bytes!("../icons/microsoft/image_alt_text_20_regular.svg")),
    ("arrangeAll", include_bytes!("../icons/microsoft/window_arrow_up_20_regular.svg")),
    ("autofit", include_bytes!("../icons/microsoft/resize_20_regular.svg")),
    ("bibliography", include_bytes!("../icons/microsoft/book_20_regular.svg")),
    ("blankPage", include_bytes!("../icons/microsoft/document_20_regular.svg")),
    ("blockAuthors", include_bytes!("../icons/microsoft/person_prohibited_20_regular.svg")),
    ("bold", include_bytes!("../icons/microsoft/text_bold_20_regular.svg")),
    ("wordcraft.bookmark", include_bytes!("../icons/microsoft/bookmark_20_regular.svg")),
    ("borderPainter", include_bytes!("../icons/microsoft/paint_brush_20_regular.svg")),
    ("borders", include_bytes!("../icons/microsoft/border_all_20_regular.svg")),
    ("breaks", include_bytes!("../icons/microsoft/document_page_break_20_regular.svg")),
    ("bringForward", include_bytes!("../icons/microsoft/arrow_up_20_regular.svg")),
    ("bullets", include_bytes!("../icons/microsoft/text_bullet_list_ltr_20_regular.svg")),
    ("canvas", include_bytes!("../icons/microsoft/draw_image_20_regular.svg")),
    ("caption", include_bytes!("../icons/microsoft/comment_20_regular.svg")),
    ("case", include_bytes!("../icons/microsoft/text_case_title_20_regular.svg")),
    ("ccCheckBox", include_bytes!("../icons/ccCheckBox.svg")),
    ("ccComboBox", include_bytes!("../icons/ccComboBox.svg")),
    ("ccDate", include_bytes!("../icons/ccDate.svg")),
    ("ccDropDown", include_bytes!("../icons/ccDropDown.svg")),
    ("ccGallery", include_bytes!("../icons/ccGallery.svg")),
    ("ccPicture", include_bytes!("../icons/ccPicture.svg")),
    ("ccPlainText", include_bytes!("../icons/ccPlainText.svg")),
    ("ccRepeat", include_bytes!("../icons/ccRepeat.svg")),
    ("ccRichText", include_bytes!("../icons/microsoft/text_field_20_regular.svg")),
    ("cellAlign", include_bytes!("../icons/microsoft/text_align_center_20_regular.svg")),
    ("cellMargins", include_bytes!("../icons/microsoft/table_cell_edit_20_regular.svg")),
    ("changeChartType", include_bytes!("../icons/changeChartType.svg")),
    ("charborder", include_bytes!("../icons/charborder.svg")),
    ("chart", include_bytes!("../icons/microsoft/data_bar_vertical_20_regular.svg")),
    ("chartData", include_bytes!("../icons/chartData.svg")),
    ("chartTitle", include_bytes!("../icons/chartTitle.svg")),
    ("wordcraft.check", include_bytes!("../icons/check.svg")),
    ("checkErrors", include_bytes!("../icons/microsoft/text_grammar_checkmark_20_regular.svg")),
    ("chevronDoubleRight", include_bytes!("../icons/chevronDoubleRight.svg")),
    ("chevronDown", include_bytes!("../icons/chevronDown.svg")),
    ("chevronLeft", include_bytes!("../icons/chevronLeft.svg")),
    ("chevronRight", include_bytes!("../icons/chevronRight.svg")),
    ("chevronUp", include_bytes!("../icons/chevronUp.svg")),
    ("citation", include_bytes!("../icons/microsoft/text_quote_20_regular.svg")),
    ("clear", include_bytes!("../icons/microsoft/text_clear_formatting_20_regular.svg")),
    ("wordcraft.close", include_bytes!("../icons/close.svg")),
    ("closeOutline", include_bytes!("../icons/microsoft/dismiss_20_regular.svg")),
    ("colWidth", include_bytes!("../icons/colWidth.svg")),
    ("colors", include_bytes!("../icons/microsoft/color_20_regular.svg")),
    ("columns", include_bytes!("../icons/microsoft/text_column_two_20_regular.svg")),
    ("combine", include_bytes!("../icons/combine.svg")),
    ("comment", include_bytes!("../icons/microsoft/comment_20_regular.svg")),
    ("compare", include_bytes!("../icons/microsoft/document_split_hint_20_regular.svg")),
    ("wordcraft.copy", include_bytes!("../icons/microsoft/copy_20_regular.svg")),
    ("coverPage", include_bytes!("../icons/microsoft/document_page_top_left_20_regular.svg")),
    ("wordcraft.crop", include_bytes!("../icons/microsoft/crop_20_regular.svg")),
    ("crossRef", include_bytes!("../icons/microsoft/link_20_regular.svg")),
    ("cut", include_bytes!("../icons/microsoft/cut_20_regular.svg")),
    ("darkMode", include_bytes!("../icons/microsoft/weather_moon_20_regular.svg")),
    ("dataLabels", include_bytes!("../icons/dataLabels.svg")),
    ("dateTime", include_bytes!("../icons/dateTime.svg")),
    ("deleteComment", include_bytes!("../icons/microsoft/comment_dismiss_20_regular.svg")),
    ("deleteTable", include_bytes!("../icons/microsoft/table_delete_row_20_regular.svg")),
    ("demote", include_bytes!("../icons/demote.svg")),
    ("designMode", include_bytes!("../icons/microsoft/design_ideas_20_regular.svg")),
    ("dictate", include_bytes!("../icons/microsoft/mic_20_regular.svg")),
    ("discord", include_bytes!("../icons/microsoft/chat_20_regular.svg")),
    ("discordPill", include_bytes!("../icons/discordPill.svg")),
    ("distributeCols", include_bytes!("../icons/microsoft/table_column_top_bottom_20_regular.svg")),
    ("distributeRows", include_bytes!("../icons/microsoft/align_space_evenly_vertical_20_regular.svg")),
    ("docPrefs", include_bytes!("../icons/microsoft/document_settings_20_regular.svg")),
    ("documentTemplate", include_bytes!("../icons/microsoft/document_text_20_regular.svg")),
    ("draft", include_bytes!("../icons/microsoft/document_edit_20_regular.svg")),
    ("draw", include_bytes!("../icons/microsoft/draw_shape_20_regular.svg")),
    ("drawTable", include_bytes!("../icons/microsoft/table_edit_20_regular.svg")),
    ("dropCap", include_bytes!("../icons/microsoft/text_font_size_20_regular.svg")),
    ("dropdown", include_bytes!("../icons/dropdown.svg")),
    ("editRecipients", include_bytes!("../icons/microsoft/people_edit_20_regular.svg")),
    ("editor", include_bytes!("../icons/microsoft/text_proofing_tools_20_regular.svg")),
    ("effects", include_bytes!("../icons/effects.svg")),
    ("effectsDesign", include_bytes!("../icons/microsoft/sparkle_20_regular.svg")),
    ("enclose", include_bytes!("../icons/enclose.svg")),
    ("endnote", include_bytes!("../icons/endnote.svg")),
    ("envelope", include_bytes!("../icons/microsoft/mail_20_regular.svg")),
    ("equation", include_bytes!("../icons/microsoft/math_formula_20_regular.svg")),
    ("wordcraft.eraser", include_bytes!("../icons/microsoft/eraser_20_regular.svg")),
    ("wordcraft.export", include_bytes!("../icons/export.svg")),
    ("wordcraft.file", include_bytes!("../icons/file.svg")),
    ("find", include_bytes!("../icons/microsoft/search_20_regular.svg")),
    ("finish", include_bytes!("../icons/microsoft/checkmark_circle_20_regular.svg")),
    ("first", include_bytes!("../icons/first.svg")),
    ("fitOnePage", include_bytes!("../icons/microsoft/document_one_page_20_regular.svg")),
    ("focus", include_bytes!("../icons/microsoft/target_20_regular.svg")),
    ("wordcraft.folder", include_bytes!("../icons/folder.svg")),
    ("fontMissing", include_bytes!("../icons/fontMissing.svg")),
    ("fontcolor", include_bytes!("../icons/microsoft/text_color_20_regular.svg")),
    ("fontdialog", include_bytes!("../icons/fontdialog.svg")),
    ("fonts", include_bytes!("../icons/microsoft/text_font_20_regular.svg")),
    ("footer", include_bytes!("../icons/microsoft/document_footer_20_regular.svg")),
    ("footnote", include_bytes!("../icons/microsoft/text_footnote_20_regular.svg")),
    ("formula", include_bytes!("../icons/microsoft/math_formula_20_regular.svg")),
    ("fullScreen", include_bytes!("../icons/microsoft/full_screen_maximize_20_regular.svg")),
    ("greetingLine", include_bytes!("../icons/greetingLine.svg")),
    ("gridlines", include_bytes!("../icons/microsoft/grid_20_regular.svg")),
    ("group", include_bytes!("../icons/group.svg")),
    ("grow", include_bytes!("../icons/microsoft/font_increase_20_regular.svg")),
    ("header", include_bytes!("../icons/microsoft/document_header_20_regular.svg")),
    ("help", include_bytes!("../icons/microsoft/question_circle_20_regular.svg")),
    ("hideInk", include_bytes!("../icons/microsoft/eye_off_20_regular.svg")),
    ("highlight", include_bytes!("../icons/microsoft/highlight_20_regular.svg")),
    ("highlightFields", include_bytes!("../icons/highlightFields.svg")),
    ("highlightNoColor", include_bytes!("../icons/highlightNoColor.svg")),
    ("homeFolder", include_bytes!("../icons/homeFolder.svg")),
    ("hyphenation", include_bytes!("../icons/microsoft/text_underline_20_regular.svg")),
    ("icons", include_bytes!("../icons/microsoft/emoji_20_regular.svg")),
    ("immersive", include_bytes!("../icons/microsoft/book_open_20_regular.svg")),
    ("indent", include_bytes!("../icons/microsoft/text_indent_increase_ltr_20_regular.svg")),
    ("indentLeft", include_bytes!("../icons/indentLeft.svg")),
    ("indentRight", include_bytes!("../icons/indentRight.svg")),
    ("index", include_bytes!("../icons/microsoft/text_bullet_list_square_20_regular.svg")),
    ("wordcraft.info", include_bytes!("../icons/info.svg")),
    ("inkToMath", include_bytes!("../icons/microsoft/math_symbols_20_regular.svg")),
    ("inkToShape", include_bytes!("../icons/microsoft/shapes_20_regular.svg")),
    ("insertAbove", include_bytes!("../icons/microsoft/table_insert_row_20_regular.svg")),
    ("insertBelow", include_bytes!("../icons/microsoft/table_insert_row_20_regular.svg")),
    ("insertLeft", include_bytes!("../icons/microsoft/table_insert_column_20_regular.svg")),
    ("insertRight", include_bytes!("../icons/microsoft/table_insert_column_20_regular.svg")),
    ("interfaceTheme", include_bytes!("../icons/microsoft/dark_theme_20_regular.svg")),
    ("italic", include_bytes!("../icons/microsoft/text_italic_20_regular.svg")),
    ("justify", include_bytes!("../icons/microsoft/text_align_justify_20_regular.svg")),
    ("labels", include_bytes!("../icons/labels.svg")),
    ("language", include_bytes!("../icons/microsoft/globe_20_regular.svg")),
    ("wordcraft.lasso", include_bytes!("../icons/lasso.svg")),
    ("last", include_bytes!("../icons/last.svg")),
    ("launcher", include_bytes!("../icons/launcher.svg")),
    ("legend", include_bytes!("../icons/legend.svg")),
    ("lineNumbers", include_bytes!("../icons/microsoft/text_number_list_ltr_20_regular.svg")),
    ("lineSpacing", include_bytes!("../icons/microsoft/text_line_spacing_20_regular.svg")),
    ("wordcraft.link", include_bytes!("../icons/microsoft/link_20_regular.svg")),
    ("macros", include_bytes!("../icons/microsoft/record_20_regular.svg")),
    ("mailMerge", include_bytes!("../icons/microsoft/mail_multiple_20_regular.svg")),
    ("margins", include_bytes!("../icons/microsoft/document_margins_20_regular.svg")),
    ("markCitation", include_bytes!("../icons/microsoft/bookmark_add_20_regular.svg")),
    ("markEntry", include_bytes!("../icons/microsoft/bookmark_20_regular.svg")),
    ("markdownSource", include_bytes!("../icons/microsoft/code_20_regular.svg")),
    ("markup", include_bytes!("../icons/microsoft/comment_edit_20_regular.svg")),
    ("matchFields", include_bytes!("../icons/microsoft/link_multiple_20_regular.svg")),
    ("merge", include_bytes!("../icons/microsoft/table_cells_merge_20_regular.svg")),
    ("mergeField", include_bytes!("../icons/microsoft/mail_template_20_regular.svg")),
    ("wordcraft.minus", include_bytes!("../icons/minus.svg")),
    ("models3d", include_bytes!("../icons/models3d.svg")),
    ("wordcraft.more", include_bytes!("../icons/more.svg")),
    ("multilevel", include_bytes!("../icons/microsoft/text_bullet_list_tree_20_regular.svg")),
    ("multiplePages", include_bytes!("../icons/microsoft/document_multiple_20_regular.svg")),
    ("navPane", include_bytes!("../icons/navPane.svg")),
    ("newComment", include_bytes!("../icons/microsoft/comment_add_20_regular.svg")),
    ("newWindow", include_bytes!("../icons/microsoft/window_new_20_regular.svg")),
    ("next", include_bytes!("../icons/next.svg")),
    ("nextChange", include_bytes!("../icons/microsoft/arrow_circle_right_20_regular.svg")),
    ("nextComment", include_bytes!("../icons/microsoft/comment_arrow_right_20_regular.svg")),
    ("nextFootnote", include_bytes!("../icons/nextFootnote.svg")),
    ("numbering", include_bytes!("../icons/microsoft/text_number_list_ltr_20_regular.svg")),
    ("object", include_bytes!("../icons/object.svg")),
    ("onePage", include_bytes!("../icons/microsoft/document_one_page_20_regular.svg")),
    ("onlinePicture", include_bytes!("../icons/onlinePicture.svg")),
    ("wordcraft.open", include_bytes!("../icons/microsoft/folder_open_20_regular.svg")),
    ("options", include_bytes!("../icons/options.svg")),
    ("orientation", include_bytes!("../icons/microsoft/document_landscape_20_regular.svg")),
    ("outdent", include_bytes!("../icons/microsoft/text_indent_decrease_ltr_20_regular.svg")),
    ("outline", include_bytes!("../icons/microsoft/text_bullet_list_tree_20_regular.svg")),
    ("outlineBody", include_bytes!("../icons/microsoft/text_paragraph_20_regular.svg")),
    ("outlineCollapse", include_bytes!("../icons/microsoft/arrow_minimize_vertical_20_regular.svg")),
    ("outlineDemote", include_bytes!("../icons/microsoft/arrow_right_20_regular.svg")),
    ("outlineDown", include_bytes!("../icons/microsoft/arrow_down_20_regular.svg")),
    ("outlineExpand", include_bytes!("../icons/microsoft/arrow_maximize_vertical_20_regular.svg")),
    ("outlinePromote", include_bytes!("../icons/microsoft/arrow_left_20_regular.svg")),
    ("outlineTop", include_bytes!("../icons/microsoft/arrow_upload_20_regular.svg")),
    ("outlineUp", include_bytes!("../icons/microsoft/arrow_up_20_regular.svg")),
    ("pageBorders", include_bytes!("../icons/pageBorders.svg")),
    ("pageHalf", include_bytes!("../icons/pageHalf.svg")),
    ("hideWhiteSpace", include_bytes!("../icons/hideWhiteSpace.svg")),
    ("pageBreak", include_bytes!("../icons/microsoft/document_page_break_20_regular.svg")),
    ("pageColor", include_bytes!("../icons/microsoft/color_background_20_regular.svg")),
    ("pageNumber", include_bytes!("../icons/microsoft/number_symbol_20_regular.svg")),
    ("pageWidth", include_bytes!("../icons/microsoft/arrow_autofit_width_20_regular.svg")),
    ("painter", include_bytes!("../icons/microsoft/paint_brush_20_regular.svg")),
    ("paraSpacing", include_bytes!("../icons/microsoft/text_line_spacing_20_regular.svg")),
    ("pastCitation", include_bytes!("../icons/pastCitation.svg")),
    ("paste", include_bytes!("../icons/microsoft/clipboard_paste_20_regular.svg")),
    ("pen", include_bytes!("../icons/microsoft/pen_20_regular.svg")),
    ("wordcraft.pencil", include_bytes!("../icons/pencil.svg")),
    ("phonetic", include_bytes!("../icons/phonetic.svg")),
    ("picture", include_bytes!("../icons/microsoft/image_20_regular.svg")),
    ("wordcraft.pilcrow", include_bytes!("../icons/microsoft/text_paragraph_20_regular.svg")),
    ("wordcraft.pin", include_bytes!("../icons/pin.svg")),
    ("wordcraft.plus", include_bytes!("../icons/plus.svg")),
    ("position", include_bytes!("../icons/microsoft/position_to_front_20_regular.svg")),
    ("prevChange", include_bytes!("../icons/microsoft/arrow_circle_left_20_regular.svg")),
    ("prevComment", include_bytes!("../icons/microsoft/comment_arrow_left_20_regular.svg")),
    ("preview", include_bytes!("../icons/microsoft/eye_20_regular.svg")),
    ("previous", include_bytes!("../icons/previous.svg")),
    ("print", include_bytes!("../icons/microsoft/print_20_regular.svg")),
    ("printLayout", include_bytes!("../icons/microsoft/document_20_regular.svg")),
    ("promote", include_bytes!("../icons/promote.svg")),
    ("properties", include_bytes!("../icons/microsoft/info_20_regular.svg")),
    ("protect", include_bytes!("../icons/protect.svg")),
    ("quickParts", include_bytes!("../icons/microsoft/puzzle_piece_20_regular.svg")),
    ("readAloud", include_bytes!("../icons/microsoft/speaker_2_20_regular.svg")),
    ("readMode", include_bytes!("../icons/microsoft/book_open_20_regular.svg")),
    ("recipients", include_bytes!("../icons/microsoft/people_20_regular.svg")),
    ("recover", include_bytes!("../icons/recover.svg")),
    ("wordcraft.redo", include_bytes!("../icons/microsoft/arrow_redo_20_regular.svg")),
    ("reject", include_bytes!("../icons/microsoft/dismiss_20_regular.svg")),
    ("repeatHeader", include_bytes!("../icons/microsoft/table_freeze_row_20_regular.svg")),
    ("replace", include_bytes!("../icons/microsoft/text_change_case_20_regular.svg")),
    ("replay", include_bytes!("../icons/microsoft/replay_20_regular.svg")),
    ("replayForward", include_bytes!("../icons/replayForward.svg")),
    ("replayPause", include_bytes!("../icons/replayPause.svg")),
    ("replayPlay", include_bytes!("../icons/replayPlay.svg")),
    ("replayRewind", include_bytes!("../icons/replayRewind.svg")),
    ("researcher", include_bytes!("../icons/microsoft/search_info_20_regular.svg")),
    ("resetGraphic", include_bytes!("../icons/resetGraphic.svg")),
    ("resolve", include_bytes!("../icons/resolve.svg")),
    ("restrict", include_bytes!("../icons/microsoft/lock_closed_20_regular.svg")),
    ("reviewingPane", include_bytes!("../icons/microsoft/panel_right_20_regular.svg")),
    ("rotate", include_bytes!("../icons/rotate.svg")),
    ("rowHeight", include_bytes!("../icons/rowHeight.svg")),
    ("wordcraft.ruler", include_bytes!("../icons/microsoft/ruler_20_regular.svg")),
    ("rules", include_bytes!("../icons/microsoft/text_bullet_list_20_regular.svg")),
    ("wordcraft.save", include_bytes!("../icons/microsoft/save_20_regular.svg")),
    ("saveAs", include_bytes!("../icons/saveAs.svg")),
    ("screenshot", include_bytes!("../icons/screenshot.svg")),
    ("wordcraft.search", include_bytes!("../icons/microsoft/search_20_regular.svg")),
    ("select", include_bytes!("../icons/microsoft/cursor_20_regular.svg")),
    ("selectTable", include_bytes!("../icons/microsoft/table_20_regular.svg")),
    ("selectionPane", include_bytes!("../icons/microsoft/layer_20_regular.svg")),
    ("sendBackward", include_bytes!("../icons/microsoft/arrow_down_20_regular.svg")),
    ("setDefault", include_bytes!("../icons/microsoft/checkmark_20_regular.svg")),
    ("shading", include_bytes!("../icons/microsoft/paint_bucket_20_regular.svg")),
    ("shadingNoBar", include_bytes!("../icons/shadingNoBar.svg")),
    ("shape.arrow", include_bytes!("../icons/shape.arrow.svg")),
    ("shape.curvedArrowConnector", include_bytes!("../icons/shape.curvedArrowConnector.svg")),
    ("shape.curvedConnector", include_bytes!("../icons/shape.curvedConnector.svg")),
    ("shape.diamond", include_bytes!("../icons/shape.diamond.svg")),
    ("shape.elbowArrowConnector", include_bytes!("../icons/shape.elbowArrowConnector.svg")),
    ("shape.elbowConnector", include_bytes!("../icons/shape.elbowConnector.svg")),
    ("shape.ellipse", include_bytes!("../icons/shape.ellipse.svg")),
    ("shape.heart", include_bytes!("../icons/shape.heart.svg")),
    ("shape.line", include_bytes!("../icons/shape.line.svg")),
    ("shape.rectangle", include_bytes!("../icons/shape.rectangle.svg")),
    ("shape.roundedRectangle", include_bytes!("../icons/shape.roundedRectangle.svg")),
    ("shape.star", include_bytes!("../icons/shape.star.svg")),
    ("shape.straightArrowConnector", include_bytes!("../icons/shape.straightArrowConnector.svg")),
    ("shape.straightConnector", include_bytes!("../icons/shape.straightConnector.svg")),
    ("shape.triangle", include_bytes!("../icons/shape.triangle.svg")),
    ("shapeEffects", include_bytes!("../icons/microsoft/sparkle_20_regular.svg")),
    ("shapes", include_bytes!("../icons/microsoft/shapes_20_regular.svg")),
    ("share", include_bytes!("../icons/share.svg")),
    ("showComments", include_bytes!("../icons/microsoft/comment_multiple_20_regular.svg")),
    ("showNotes", include_bytes!("../icons/showNotes.svg")),
    ("shrink", include_bytes!("../icons/microsoft/font_decrease_20_regular.svg")),
    ("sideBySide", include_bytes!("../icons/microsoft/panel_left_contract_20_regular.svg")),
    ("sun", include_bytes!("../icons/sun.svg")),
    ("sideToSide", include_bytes!("../icons/microsoft/arrow_swap_20_regular.svg")),
    ("signature", include_bytes!("../icons/signature.svg")),
    ("size", include_bytes!("../icons/microsoft/document_20_regular.svg")),
    ("smartArt", include_bytes!("../icons/microsoft/flow_20_regular.svg")),
    ("smartArtColors", include_bytes!("../icons/smartArtColors.svg")),
    ("smartArtLayouts", include_bytes!("../icons/smartArtLayouts.svg")),
    ("wordcraft.sort", include_bytes!("../icons/microsoft/arrow_sort_20_regular.svg")),
    ("sources", include_bytes!("../icons/microsoft/library_20_regular.svg")),
    ("spaceAfter", include_bytes!("../icons/spaceAfter.svg")),
    ("spaceBefore", include_bytes!("../icons/spaceBefore.svg")),
    ("spelling", include_bytes!("../icons/microsoft/text_grammar_wand_20_regular.svg")),
    ("wordcraft.split", include_bytes!("../icons/split.svg")),
    ("splitCells", include_bytes!("../icons/microsoft/table_cells_split_20_regular.svg")),
    ("splitTable", include_bytes!("../icons/microsoft/table_split_20_regular.svg")),
    ("strike", include_bytes!("../icons/microsoft/text_strikethrough_20_regular.svg")),
    ("styles", include_bytes!("../icons/microsoft/text_font_20_regular.svg")),
    ("stylesPane", include_bytes!("../icons/stylesPane.svg")),
    ("subscript", include_bytes!("../icons/microsoft/text_subscript_20_regular.svg")),
    ("superscript", include_bytes!("../icons/microsoft/text_superscript_20_regular.svg")),
    ("switchWindows", include_bytes!("../icons/microsoft/window_multiple_20_regular.svg")),
    ("symbol", include_bytes!("../icons/microsoft/symbols_20_regular.svg")),
    ("syncScroll", include_bytes!("../icons/microsoft/arrow_sync_20_regular.svg")),
    ("table", include_bytes!("../icons/microsoft/table_20_regular.svg")),
    ("tableOfAuthorities", include_bytes!("../icons/microsoft/book_20_regular.svg")),
    ("tableOfFigures", include_bytes!("../icons/tableOfFigures.svg")),
    ("tableStyleOptions", include_bytes!("../icons/microsoft/table_settings_20_regular.svg")),
    ("tableStyles", include_bytes!("../icons/microsoft/table_simple_20_regular.svg")),
    ("textBox", include_bytes!("../icons/microsoft/text_t_20_regular.svg")),
    ("textBoxLink", include_bytes!("../icons/microsoft/link_20_regular.svg")),
    ("textBoxUnlink", include_bytes!("../icons/microsoft/link_dismiss_20_regular.svg")),
    ("textDirection", include_bytes!("../icons/microsoft/text_direction_rotate_90_right_20_regular.svg")),
    ("textFill", include_bytes!("../icons/microsoft/text_color_20_regular.svg")),
    ("textLtr", include_bytes!("../icons/microsoft/text_direction_horizontal_ltr_20_regular.svg")),
    ("textOutline", include_bytes!("../icons/microsoft/text_edit_style_20_regular.svg")),
    ("textPane", include_bytes!("../icons/textPane.svg")),
    ("textRtl", include_bytes!("../icons/microsoft/text_direction_horizontal_rtl_20_regular.svg")),
    ("themes", include_bytes!("../icons/microsoft/color_20_regular.svg")),
    ("thesaurus", include_bytes!("../icons/microsoft/book_letter_20_regular.svg")),
    ("thickness", include_bytes!("../icons/microsoft/line_thickness_20_regular.svg")),
    ("toText", include_bytes!("../icons/microsoft/text_t_20_regular.svg")),
    ("toc", include_bytes!("../icons/microsoft/text_bullet_list_square_20_regular.svg")),
    ("trackChanges", include_bytes!("../icons/microsoft/document_edit_20_regular.svg")),
    ("transform", include_bytes!("../icons/microsoft/text_effects_20_regular.svg")),
    ("translate", include_bytes!("../icons/microsoft/translate_20_regular.svg")),
    ("underline", include_bytes!("../icons/microsoft/text_underline_20_regular.svg")),
    ("wordcraft.undo", include_bytes!("../icons/microsoft/arrow_undo_20_regular.svg")),
    ("unlinkCitations", include_bytes!("../icons/unlinkCitations.svg")),
    ("update", include_bytes!("../icons/microsoft/arrow_sync_20_regular.svg")),
    ("updateTable", include_bytes!("../icons/microsoft/arrow_sync_20_regular.svg")),
    ("user", include_bytes!("../icons/user.svg")),
    ("vertical", include_bytes!("../icons/microsoft/text_direction_vertical_20_regular.svg")),
    ("video", include_bytes!("../icons/video.svg")),
    ("watermark", include_bytes!("../icons/microsoft/drop_20_regular.svg")),
    ("webLayout", include_bytes!("../icons/microsoft/globe_20_regular.svg")),
    ("wordArt", include_bytes!("../icons/microsoft/text_font_size_20_regular.svg")),
    ("wordCount", include_bytes!("../icons/microsoft/text_word_count_20_regular.svg")),
    ("wrapText", include_bytes!("../icons/wrapText.svg")),
    ("zoom", include_bytes!("../icons/microsoft/zoom_in_20_regular.svg")),
    ("zoom100", include_bytes!("../icons/microsoft/zoom_fit_20_regular.svg")),
    ("zoomIn", include_bytes!("../icons/microsoft/zoom_in_20_regular.svg")),
    ("zoomOut", include_bytes!("../icons/microsoft/zoom_out_20_regular.svg")),
];

/// The app icon set. Every document is drawn with the pen width 1.25 of the 20-unit view box,
/// which the framework scales to its own stroke. The Format Painter's yellow bar is a fill drawn
/// under the icon, so its outline keeps its full stroke instead of the fixed layer covering it.
pub static WORDCRAFT_ICONS: AppIcons = AppIcons::new("wordcraft", Some(1.25), WORDCRAFT_ICONS_TABLE).with_fills(&[(
    "painter",
    include_bytes!("../icons/painter-fill.svg"),
    [0xF2, 0xC8, 0x11, 0xFF],
)]);

/// Registers the app icon set beside the framework's catalog; runs before the first pass.
pub fn register() {
    register_app_icons(&WORDCRAFT_ICONS);
}

/// The app icons whose names the framework's catalog also has. The catalog wins a clash, so the
/// app registers its own drawings of these as `wordcraft.<name>`, and [`id`] names them so.
/// The icon art's fixed inks, the same in every theme: the red, green, orange and pink the SVG
/// icon set draws with (`icons/*.svg`), and the soft shadow under the Text Effects letter. The
/// text-drawn glyphs (`glyphs.rs`) take theirs from here; every other ink comes from the theme.
pub(crate) const ART_RED: Color32 = Color32::from_rgb(0xD1, 0x3B, 0x3B);
pub(crate) const ART_GREEN: Color32 = Color32::from_rgb(0x2E, 0x8B, 0x57);
pub(crate) const ART_ORANGE: Color32 = Color32::from_rgb(0xE0, 0x7B, 0x1F);
pub(crate) const ART_PINK: Color32 = Color32::from_rgb(0xE8, 0x6F, 0xA0);
pub(crate) const ART_SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 40);

const OWN_OVER_CATALOG: &[(&str, &str)] = &[
    ("bookmark", "wordcraft.bookmark"),
    ("check", "wordcraft.check"),
    ("close", "wordcraft.close"),
    ("copy", "wordcraft.copy"),
    ("crop", "wordcraft.crop"),
    ("eraser", "wordcraft.eraser"),
    ("export", "wordcraft.export"),
    ("file", "wordcraft.file"),
    ("folder", "wordcraft.folder"),
    ("info", "wordcraft.info"),
    ("lasso", "wordcraft.lasso"),
    ("link", "wordcraft.link"),
    ("minus", "wordcraft.minus"),
    ("more", "wordcraft.more"),
    ("open", "wordcraft.open"),
    ("pencil", "wordcraft.pencil"),
    ("pilcrow", "wordcraft.pilcrow"),
    ("pin", "wordcraft.pin"),
    ("plus", "wordcraft.plus"),
    ("redo", "wordcraft.redo"),
    ("ruler", "wordcraft.ruler"),
    ("save", "wordcraft.save"),
    ("search", "wordcraft.search"),
    ("sort", "wordcraft.sort"),
    ("split", "wordcraft.split"),
    ("undo", "wordcraft.undo"),
];

/// The icon WordCraft draws for `name`: its own drawing where the framework's catalog has the
/// same name, else `name` itself.
pub fn id(name: &'static str) -> IconId {
    match OWN_OVER_CATALOG.iter().find(|(plain, _)| *plain == name) {
        Some((_, own)) => IconId::new(own),
        None => IconId::new(name),
    }
}

/// The icon `name` shows in a ribbon button or group: the icon is drawn as text in the interface font
/// when it shows a letter or a symbol (see `glyphs`), else it is the SVG document of [`id`].
/// Names whose icon is a Microsoft Fluent SVG on every tab: they skip the text glyphs of [`glyphs::ICONS`].
const MICROSOFT_NAMES: &[&str] = &[
    "accessibility",
    "addPen",
    "addText",
    "alignText",
    "altText",
    "arrangeAll",
    "autofit",
    "bibliography",
    "blankPage",
    "blockAuthors",
    "borderPainter",
    "breaks",
    "bringForward",
    "canvas",
    "caption",
    "ccRichText",
    "cellAlign",
    "cellMargins",
    "chart",
    "checkErrors",
    "citation",
    "closeOutline",
    "colors",
    "compare",
    "coverPage",
    "crossRef",
    "darkMode",
    "deleteComment",
    "deleteTable",
    "designMode",
    "discord",
    "distributeCols",
    "distributeRows",
    "docPrefs",
    "documentTemplate",
    "draft",
    "drawTable",
    "dropCap",
    "editRecipients",
    "effectsDesign",
    "envelope",
    "finish",
    "fitOnePage",
    "focus",
    "fonts",
    "footnote",
    "formula",
    "fullScreen",
    "gridlines",
    "help",
    "hideInk",
    "hyphenation",
    "icons",
    "immersive",
    "index",
    "inkToMath",
    "inkToShape",
    "insertAbove",
    "insertBelow",
    "insertLeft",
    "insertRight",
    "interfaceTheme",
    "language",
    "lineNumbers",
    "macros",
    "mailMerge",
    "markCitation",
    "markEntry",
    "markdownSource",
    "markup",
    "matchFields",
    "merge",
    "mergeField",
    "multiplePages",
    "newComment",
    "newWindow",
    "nextChange",
    "nextComment",
    "onePage",
    "outline",
    "outlineBody",
    "outlineCollapse",
    "outlineDemote",
    "outlineDown",
    "outlineExpand",
    "outlinePromote",
    "outlineTop",
    "outlineUp",
    "pageBorders",
    "pageBreak",
    "pageColor",
    "pageNumber",
    "pageWidth",
    "paraSpacing",
    "pen",
    "position",
    "prevChange",
    "prevComment",
    "preview",
    "printLayout",
    "properties",
    "quickParts",
    "readAloud",
    "readMode",
    "recipients",
    "repeatHeader",
    "replay",
    "researcher",
    "restrict",
    "reviewingPane",
    "rules",
    "selectTable",
    "selectionPane",
    "sendBackward",
    "setDefault",
    "shapeEffects",
    "shapes",
    "showComments",
    "sideBySide",
    "sideToSide",
    "size",
    "smartArt",
    "sort",
    "sources",
    "spelling",
    "splitCells",
    "splitTable",
    "switchWindows",
    "syncScroll",
    "tableOfAuthorities",
    "tableStyleOptions",
    "tableStyles",
    "textBox",
    "textBoxLink",
    "textBoxUnlink",
    "textDirection",
    "textFill",
    "textOutline",
    "themes",
    "thesaurus",
    "thickness",
    "toText",
    "toc",
    "trackChanges",
    "transform",
    "translate",
    "update",
    "updateTable",
    "vertical",
    "watermark",
    "webLayout",
    "wordArt",
    "wordCount",
    "zoom100",
    "zoomIn",
    "zoomOut",
];

pub fn spec(name: &'static str) -> IconSpec<'static> {
    if MICROSOFT_NAMES.contains(&name) {
        return IconSpec::svg(id(name));
    }
    if matches!(name, "bold" | "italic" | "underline" | "strike" | "subscript" | "superscript" | "alignLeft" | "alignCenter" | "alignRight" | "justify" | "bullets" | "numbering" | "multilevel" | "indent" | "outdent" | "paste" | "cut" | "copy" | "painter" | "grow" | "shrink" | "case" | "clear" | "fontcolor" | "highlight" | "lineSpacing" | "textLtr" | "textRtl" | "find" | "replace" | "select" | "paragraph" | "pilcrow" | "font" | "table" | "picture" | "link" | "comment" | "pageNumbers" | "header" | "footer" | "symbol" | "equation" | "undo" | "redo" | "save" | "print" | "search" | "ruler" | "columns" | "orientation" | "margins" | "zoom" | "editor" | "dictate" | "draw" | "styles" | "borders" | "shading" | "wordcount" | "accept" | "reject" | "open") { return IconSpec::svg(id(name)); }
    match glyphs::ICONS.iter().find(|icon| icon.0 == name) {
        Some(icon) => IconSpec::glyph(icon),
        None => IconSpec::svg(id(name)),
    }
}

/// The icon a command's button shows outside its own ribbon group (custom groups, the Quick
/// Access Toolbar): the one its ribbon button uses, which is usually named after the id's last
/// part. A name the set doesn't have draws the framework's fallback tile.
pub fn for_command(id: &str) -> IconSpec<'static> {
    const ICONS: &[(&str, &str)] = &[
        ("arrange.wrap", "wrapText"),
        ("draw.highlighter", "highlight"),
        ("format.border", "charborder"),
        ("format.color", "fontcolor"),
        ("format.growFont", "grow"),
        ("format.shrinkFont", "shrink"),
        ("format.strikethrough", "strike"),
        ("format.highlight", "highlight"),
        ("insert.signatureLine", "signature"),
        ("mailings.envelopes", "envelope"),
        ("mailings.insertField", "mergeField"),
        ("para.ltr", "textLtr"),
        ("para.rtl", "textRtl"),
        ("para.bullets", "bullets"),
        ("para.numbering", "numbering"),
        ("table.insertRowAbove", "insertAbove"),
        ("view.commentsPane", "showComments"),
        ("view.marks", "pilcrow"),
        ("edit.repeat", "redo"),
        ("file.new", "blankPage"),
        ("tools.customizeRibbon", "more"),
    ];
    let name: Cow<'static, str> = match ICONS.iter().find(|(c, _)| *c == id) {
        Some((_, icon)) => Cow::Borrowed(icon),
        None => Cow::Owned(id.rsplit('.').next().unwrap_or(id).to_owned()),
    };
    for plain in ["undo", "redo", "save", "print", "open"] {
        if name == plain {
            return spec(plain);
        }
    }
    // The toolbar draws a command the Microsoft way even when its ribbon button is a text glyph (Clear Formatting).
    if name == "clear" {
        return IconSpec::svg(IconId::new("clear"));
    }
    // A text glyph is found by the plain name (`pilcrow`); the app's own SVG of a catalog name
    // (`wordcraft.pilcrow`) applies only to the SVG fallback.
    if let Some(icon) = glyphs::ICONS.iter().find(|icon| icon.0 == name) {
        return IconSpec::glyph(icon);
    }
    match OWN_OVER_CATALOG.iter().find(|(plain, _)| *plain == name) {
        Some((_, own)) => IconSpec::svg(IconId::new(own)),
        None => IconSpec::svg(IconId::from(name)),
    }
}

/// An Insert › Icons library icon as a value glyph, drawn from the same path data the inserted
/// picture is rendered from (`wordcraft_render::icon_lib`).
#[derive(craft::ui::contract::MemoProps)]
pub struct LibraryGlyph {
    #[memo_props(address = "library icons are items of the static `ICONS`")]
    icon: &'static wordcraft_render::icon_lib::Icon,
}

/// The glyph of a library icon; bind it to a local so `IconSpec::glyph(&glyph)` can borrow it.
pub fn library_glyph(icon: &'static wordcraft_render::icon_lib::Icon) -> impl Glyph {
    LibraryGlyph { icon }
}

impl Glyph for LibraryGlyph {
    fn paint(&self, p: &Painter, _tokens: &UiTokens, r: Rect, c: Color32, _mirrored: bool) {
        use wordcraft_render::icon_lib::{GRID, STROKE};
        let s = r.width().min(r.height()) / GRID;
        let o = r.center() - vec2(GRID / 2.0 * s, GRID / 2.0 * s);
        let stroke = Stroke::new(STROKE * s, c);
        for piece in self.icon.pieces() {
            let pts: Vec<Pos2> = piece.points.iter().map(|q| pos2(o.x + q[0] * s, o.y + q[1] * s)).collect();
            if piece.fill {
                p.add(Shape::convex_polygon(pts, c, Stroke::NONE));
            } else if piece.closed {
                p.add(Shape::closed_line(pts, stroke));
            } else {
                // Round caps, as on the inserted picture.
                for end in [pts.first(), pts.last()].into_iter().flatten() {
                    p.circle_filled(*end, stroke.width / 2.0, c);
                }
                p.add(Shape::line(pts, stroke));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #7694: Bold, Italic and Underline draw their filled SVGs while the other letter icons beside them are
    /// drawn as text.
    #[test]
    fn bold_italic_and_underline_are_svgs_beside_the_text_letters() {
        use craft::ui::primitives::IconSource;
        for name in ["bold", "italic", "underline"] {
            assert!(matches!(spec(name).source, IconSource::Svg(_)), "{name} should draw its SVG");
        }
        assert!(matches!(spec("strike").source, IconSource::Glyph(_)));
    }

    /// The numbers of the outline path's `d` attribute, in order (the arrow's paths are only M, L, Z). The
    /// icon fills the tail and the head as two translucent paths and ends with the stroked outline of the
    /// whole arrow, which is the last.
    fn path_points(svg: &str) -> Vec<(f32, f32)> {
        let d = svg.split(" d=\"").last().and_then(|rest| rest.split('"').next()).expect("the arrow has a path");
        let nums: Vec<f32> = d
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().expect("a number"))
            .collect();
        nums.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect()
    }

    /// Every app drawing is registered under a name the framework's catalog does not have, so none
    /// is refused and replaced by the catalog's icon of the same name.
    #[test]
    fn no_app_icon_is_shadowed_by_the_catalog() {
        let catalog = craft::ui::primitives::icon_names();
        let names: Vec<&str> = WORDCRAFT_ICONS.icons.iter().map(|(name, _)| *name).collect();
        let shadowed: Vec<&&str> = names.iter().filter(|name| catalog.binary_search(name).is_ok()).collect();
        assert!(shadowed.is_empty(), "the catalog has these names: {shadowed:?}");
        for (plain, own) in OWN_OVER_CATALOG {
            assert!(names.contains(own), "{own} is not registered");
            assert_eq!(id(plain).name(), *own);
        }
        let undo = match for_command("edit.undo").source {
            craft::ui::primitives::IconSource::Svg(id) => id.name().to_owned(),
            _ => String::new(),
        };
        assert_eq!(undo, "wordcraft.undo");
    }

    /// QAT and custom-group buttons draw `view.marks` as the pilcrow text glyph, as the ribbon does, not the
    /// app's SVG of the same name.
    #[test]
    fn for_command_picks_the_text_glyph_before_the_own_svg() {
        assert!(matches!(for_command("view.marks").source, craft::ui::primitives::IconSource::Glyph(_)));
    }

    /// #6768: the Insert › Shapes Arrow tile is the block arrow that tile inserts, outlined as the
    /// document draws it, not a thin line with a head.
    #[test]
    fn the_arrow_tile_is_the_block_arrow_it_inserts() {
        let (_, bytes) = WORDCRAFT_ICONS.icons.iter().find(|(name, _)| *name == "shape.arrow").expect("shape.arrow is registered");
        let svg = std::str::from_utf8(bytes).expect("an SVG document is text");
        let got = path_points(svg);
        let want = wordcraft_doc::wrap::arrow_outline(wordcraft_doc::para::ShapeKind::Arrow, 14.0, 10.0);
        assert_eq!(got.len(), want.len(), "{got:?}");
        for ((x, y), (u, v)) in got.iter().zip(want) {
            let (ex, ey) = (3.0 + u * 14.0, 5.0 + v * 10.0);
            assert!((x - ex).abs() < 0.05 && (y - ey).abs() < 0.05, "({x}, {y}) vs ({ex}, {ey})");
        }
    }

    /// #7149 item 8: every icon name the UI source gives a button, group or menu exists in the app set or the
    /// catalog; a name that does not paints nothing. Names built at run time are not found here.
    #[test]
    fn every_icon_name_the_ui_uses_resolves() {
        fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    rs_files(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        register();
        let mut files = Vec::new();
        rs_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let (mut seen, mut missing, mut svg_only) = (0, Vec::new(), Vec::new());
        for file in files.iter().filter(|f| !f.ends_with("icons.rs")) {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            for call in ["IconId::new(\"", "icons::id(\"", "icons::spec(\""] {
                for part in text.split(call).skip(1) {
                    let Some(name) = part.split('"').next() else { continue };
                    seen += 1;
                    // A text glyph resolves only through `icons::spec`; the SVG-only calls draw its SVG instead.
                    if call != "icons::spec(\"" && glyphs::ICONS.iter().any(|g| g.0 == name) {
                        svg_only.push(format!("{name} ({}): use icons::spec", file.display()));
                        continue;
                    }
                    let known = match call {
                        "IconId::new(\"" => craft::ui::primitives::has_icon(&IconId::from(Cow::Owned(name.to_owned()))),
                        _ => {
                            glyphs::ICONS.iter().any(|g| g.0 == name)
                                || craft::ui::primitives::has_icon(&match OWN_OVER_CATALOG.iter().find(|(p, _)| *p == name) {
                                    Some((_, own)) => IconId::new(own),
                                    None => IconId::from(Cow::Owned(name.to_owned())),
                                })
                        }
                    };
                    if !known {
                        missing.push(format!("{name} ({})", file.display()));
                    }
                }
            }
        }
        assert!(seen > 200, "the scan found only {seen} names");
        assert!(missing.is_empty(), "icons used but not in the app set or the catalog: {missing:?}");
        assert!(svg_only.is_empty(), "text glyphs passed through the SVG-only IconId::new / icons::id: {svg_only:?}");
    }

    /// #7317: the `fitOnePage` app icon is a document the registry resolves and the rasteriser draws.
    /// A document the engine fails to parse or draw gives no texture, and so no shape: the tile would
    /// be blank. The pre-#7101 test painted the hand-written vector path; this checks the same icon
    /// through the SVG set that replaced it.
    #[test]
    fn fit_one_page_icon_paints_without_panic() {
        const KEY: &str = "fitOnePage";
        use craft::theme::{Contrast, Mode};
        use craft::ui::primitives::{Draw, DrawEnv, PaintRecord};
        use craft::ui::testing::{Frames, style};

        register();
        let tokens = style::tokens(Mode::Light, Contrast::Standard);
        let record = std::cell::RefCell::new(PaintRecord::default());
        let mut frames = Frames::new();
        let shapes = frames.frame_shapes(|ui| {
            let env =
                DrawEnv { tokens: &tokens, direction: craft::i18n::Direction::Ltr, ink: craft::ui::style::Ink::OnPanel, mark: Default::default() };
            let icon = IconSpec::svg(IconId::new(KEY));
            Draw::new(ui.painter(), &record, env).icon(Rect::from_min_size(Pos2::ZERO, egui::vec2(20.0, 20.0)), &icon);
        });
        assert!(!shapes.is_empty(), "{KEY} icon must paint");
    }

    /// #7450: the Dictate microphone icon parses cleanly on a `0 0 20 20` viewBox, keeps a
    /// rounded capsule (`rx >= width / 2`) clear of the U-stand cradle, and renders at 16–22 pt.
    #[test]
    fn dictate_icon_geometry_and_rendering() {
        use craft::theme::{Contrast, Mode};
        use craft::ui::testing::{Frames, style};

        let (_, bytes) = WORDCRAFT_ICONS.icons.iter().find(|(name, _)| *name == "dictate").expect("dictate is registered");
        let svg = std::str::from_utf8(bytes).expect("an SVG document is text");

        let tree = craft::ui::primitives::svg_tree::parse(bytes).expect("dictate.svg must parse as a valid SVG document");
        let size = tree.size();
        assert_eq!(size.width(), 20.0, "icon viewBox width must be 20");
        assert_eq!(size.height(), 20.0, "icon viewBox height must be 20");

        fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
            let elem = tag.split('>').next().unwrap_or(tag);
            let needle = format!("{name}=\"");
            let start = elem
                .match_indices(&needle)
                .find(|&(idx, _)| idx == 0 || elem.as_bytes()[idx - 1].is_ascii_whitespace())
                .map(|(idx, _)| idx + needle.len())?;
            let end = start + elem[start..].find('"')?;
            Some(&elem[start..end])
        }
        fn attr_str<'a>(tag: &'a str, name: &str) -> &'a str {
            attr_value(tag, name).unwrap_or_else(|| panic!("missing {name} on {tag}"))
        }
        let attr = |tag: &str, name: &str| -> f32 {
            let val = attr_str(tag, name);
            val.parse::<f32>().unwrap_or_else(|_| panic!("non-numeric {name}: {val}"))
        };

        let root = svg.split("<svg").nth(1).expect("dictate.svg must contain a root <svg> element");
        assert_eq!(attr_str(root, "viewBox"), "0 0 20 20", "root SVG viewBox must be 0 0 20 20");

        let rect = svg.split("<rect").nth(1).expect("dictate.svg must contain a <rect> capsule");
        let cap_x = attr(rect, "x");
        let cap_y = attr(rect, "y");
        let width = attr(rect, "width");
        let height = attr(rect, "height");
        let rx = attr(rect, "rx");
        let ry = attr_value(rect, "ry").map_or(rx, |ry| ry.parse::<f32>().expect("non-numeric capsule ry"));
        let cap_stroke = attr(rect, "stroke-width");
        let cradle = svg.split("<path").nth(1).expect("dictate.svg must contain a cradle <path>");
        let cradle_stroke = attr(cradle, "stroke-width");
        let half_strokes = (cap_stroke + cradle_stroke) / 2.0;

        // The cradle is one open polyline in the fixture: an absolute move followed by absolute lines.
        let cradle_points: Vec<_> = attr_str(cradle, "d")
            .trim()
            .strip_prefix('M')
            .expect("the cradle starts with an absolute move")
            .split('L')
            .map(|point| {
                let (x, y) = point.trim().split_once(|ch: char| ch == ',' || ch.is_ascii_whitespace()).expect("a cradle vertex has two coordinates");
                (
                    x.parse::<f32>().expect("cradle x"),
                    y.trim_start_matches(|ch: char| ch == ',' || ch.is_ascii_whitespace()).parse::<f32>().expect("cradle y"),
                )
            })
            .collect();
        let [first, .., last] = cradle_points.as_slice() else { panic!("the cradle needs two arms") };
        let (left, right) = (first.0.min(last.0), first.0.max(last.0));
        let bottom = cradle_points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);

        let radius = width / 2.0;
        // SVG clamps the two corner radii independently to the rectangle's half-extents.
        assert!(height >= width && rx >= radius, "the capsule needs vertical sides and full-width ends");
        assert_eq!(ry.min(height / 2.0), radius, "capsule ends must be semicircular");
        assert!(cap_y + height < bottom, "capsule bottom ({}) must stay clear of the cradle bottom ({bottom})", cap_y + height);
        assert!(
            cap_x > left && cap_x + width < right,
            "capsule x-span ({}..{}) must stay inside the cradle arms ({left}..{right})",
            cap_x,
            cap_x + width
        );

        fn dist_point_to_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
            let (vx, vy) = (b.0 - a.0, b.1 - a.1);
            let len_sq = vx * vx + vy * vy;
            let t = if len_sq > 0.0 { (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / len_sq).clamp(0.0, 1.0) } else { 0.0 };
            let (dx, dy) = (p.0 - (a.0 + t * vx), p.1 - (a.1 + t * vy));
            (dx * dx + dy * dy).sqrt()
        }
        fn dist_seg_to_axis(p: (f32, f32), q: (f32, f32), top: (f32, f32), bottom: (f32, f32)) -> f32 {
            // An interior crossing can be closer than all four endpoints. For collinear
            // segments the endpoint distances below already catch any overlap.
            if p.0 != q.0 && (p.0.min(q.0)..=p.0.max(q.0)).contains(&top.0) {
                let y = p.1 + (q.1 - p.1) * ((top.0 - p.0) / (q.0 - p.0));
                if (top.1..=bottom.1).contains(&y) {
                    return 0.0;
                }
            }
            [dist_point_to_seg(p, top, bottom), dist_point_to_seg(q, top, bottom), dist_point_to_seg(top, p, q), dist_point_to_seg(bottom, p, q)]
                .into_iter()
                .fold(f32::INFINITY, f32::min)
        }

        // The capsule is the center segment swept by a circle of this radius.
        let top = (cap_x + radius, cap_y + radius);
        let bottom = (top.0, cap_y + height - radius);
        let min_clearance = cradle_points.windows(2).map(|s| dist_seg_to_axis(s[0], s[1], top, bottom) - radius).fold(f32::INFINITY, f32::min);
        assert!(min_clearance > half_strokes, "capsule outline clearance ({min_clearance:.2}) must exceed combined half-strokes ({half_strokes:.2})");

        register();
        let tokens = style::tokens(Mode::Light, Contrast::Standard);
        let mut frames = Frames::new();
        for pt in [16.0_f32, 19.0, 20.0, 22.0] {
            let target = Rect::from_min_size(Pos2::ZERO, egui::vec2(pt, pt));
            let icon = IconSpec::svg(IconId::new("dictate"));
            let (shapes, _) = style::paint_frame(&mut frames, &tokens, craft::i18n::Direction::Ltr, craft::ui::style::Ink::OnPanel, |draw| {
                draw.icon(target, &icon)
            });
            assert!(!shapes.is_empty(), "dictate icon must paint at {pt} pt");
            let bounds = shapes.iter().map(|s| s.visual_bounding_rect()).fold(Rect::NOTHING, |acc, r| acc.union(r));
            assert!(bounds.is_positive(), "dictate icon must have positive rendered bounds at {pt} pt, got {bounds:?}");
            assert!(target.expand(1.0).contains_rect(bounds), "dictate icon at {pt} pt overflowed target {target:?}: {bounds:?}");
            assert!(
                bounds.width() >= pt * 0.5 && bounds.height() >= pt * 0.5 && bounds.width() <= 22.5 && bounds.height() <= 22.5,
                "dictate icon rendered size at {pt} pt out of 16-22 pt bounds: {bounds:?}"
            );
        }
    }
}
