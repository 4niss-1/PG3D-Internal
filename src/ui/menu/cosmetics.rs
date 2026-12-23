use hudhook::imgui::{Image, MouseButton, TextureId, Ui};

use crate::skin_library::{ApplySummary, ArmWidthMode, SkinLibrary};

pub(super) fn render(ui: &Ui, skins: &mut SkinLibrary, preview_texture: Option<TextureId>) {
    ui.text_wrapped("Import PNG skins into the local library, preview them, and apply them to this game's local registry (Windows or Wine/Proton). A separate action can submit one existing local skin through PG3D's own cloud-progress system.");
    ui.spacing();

    if ui.button("Import PNG images") {
        skins.pick_pngs();
    }
    ui.same_line();
    if ui.button("Import existing local PG3D skins") {
        skins.import_current_registry();
    }
    ui.same_line();
    if ui.button("Apply collection to PG3D") {
        skins.request_apply_confirmation();
    }

    ui.separator();
    ui.text(format!("Local library: {} skin(s)", skins.entries().len()));

    let selected = skins.selected_index();
    ui.child_window("skin-library-list")
        .size([185.0, 170.0])
        .border(true)
        .build(|| {
            if skins.entries().is_empty() {
                ui.text_wrapped("No skins yet. Import a 64x32 or 64x64 PNG.");
            } else {
                for index in 0..skins.entries().len() {
                    let name = skins.entries()[index].name.clone();
                    if ui
                        .selectable_config(&name)
                        .selected(selected == Some(index))
                        .build()
                    {
                        skins.select(index);
                    }
                }
            }
        });

    ui.same_line();
    ui.child_window("skin-preview")
        .size([210.0, 190.0])
        .border(true)
        .build(|| {
            ui.text("Texture preview");
            ui.separator();
            if let Some(texture) = preview_texture.filter(|_| skins.selected_index().is_some()) {
                Image::new(texture, [190.0, 153.5]).build(ui);
                if ui.is_item_hovered() {
                    if ui.is_mouse_dragging(MouseButton::Left) {
                        let delta = ui.io().mouse_delta;
                        skins.rotate_preview(delta[0], delta[1]);
                    }
                    let wheel = ui.io().mouse_wheel;
                    if wheel.abs() > 0.01 {
                        skins.zoom_preview(wheel);
                    }
                }
                ui.text_disabled("Drag to rotate · Scroll to zoom");
                if ui.button("Reset 3D view") {
                    skins.reset_preview();
                }
            } else {
                ui.text_wrapped("Select an imported skin to preview its 3D model.");
            }
        });

    if skins.selected_index().is_some() {
        ui.spacing();
        ui.input_text("Skin name", &mut skins.rename_buffer).build();
        if ui.button("Rename selected") {
            skins.rename_selected();
        }
        ui.same_line();
        if ui.button("Remove selected") {
            skins.remove_selected();
        }
        ui.same_line();
        if ui.button("Export PNG") {
            skins.export_selected_png();
        }

        ui.same_line();
        if ui.button("Sync selected skin to cloud") {
            skins.queue_selected_cloud_sync();
        }

        ui.same_line();
        if ui.button("Move up") {
            skins.move_selected(-1);
        }
        ui.same_line();
        if ui.button("Move down") {
            skins.move_selected(1);
        }

        ui.separator();
        ui.text("Processing options (per skin)");
        let mut options = skins.selected_options().unwrap_or_default();
        let mut changed = false;
        changed |= ui.checkbox("Automatic processing", &mut options.automatic);
        ui.indent();
        changed |= ui.checkbox("Flip arm top face", &mut options.flip_arm_top);
        changed |= ui.checkbox(
            "Remove eyeliner-overlap pixels",
            &mut options.remove_eyeline,
        );
        changed |= ui.checkbox("Merge head second layer", &mut options.merge_head);
        changed |= ui.checkbox("Merge body second layer", &mut options.merge_body);
        changed |= ui.checkbox("Merge arm second layer", &mut options.merge_arms);
        changed |= ui.checkbox("Merge leg second layer", &mut options.merge_legs);
        changed |= ui.checkbox(
            "Use left arm texture as source",
            &mut options.arm_source_left,
        );
        changed |= ui.checkbox(
            "Use left leg texture as source",
            &mut options.leg_source_left,
        );
        ui.unindent();

        let width_label = options.arm_width_mode.label();
        if let Some(_combo) = ui.begin_combo("Arm width correction", width_label) {
            for mode in [
                ArmWidthMode::Auto,
                ArmWidthMode::Force3px,
                ArmWidthMode::Force4px,
            ] {
                if ui
                    .selectable_config(mode.label())
                    .selected(options.arm_width_mode == mode)
                    .build()
                {
                    options.arm_width_mode = mode;
                    changed = true;
                }
            }
        }
        if changed {
            skins.set_selected_options(options);
        }
        if ui.button("Apply these options to all skins") {
            skins.apply_selected_options_to_all();
        }
    }

    if skins.apply_confirmation() {
        ui.separator();
        if let Some(summary) = skins.apply_preview() {
            render_apply_summary(ui, summary);
        }
        ui.text_wrapped("Existing PG3D skins will be preserved. New skins are merged into the current local collection; matching textures are not duplicated. No online services are contacted.");
        if ui.button("Confirm and apply") {
            skins.apply_to_current_prefix();
        }
        ui.same_line();
        if ui.button("Cancel") {
            skins.cancel_apply();
        }
    }

    ui.separator();
    ui.text_wrapped(skins.status());
    ui.text_wrapped(crate::game::commands::custom_skin_sync_status());
    ui.text_disabled(
        "Cloud sync submits only the selected skin already present in PG3D's local registry. The texture and registry are passed through unchanged; server acceptance is asynchronous and must be confirmed by the cloud icon in-game.",
    );
}

fn render_apply_summary(ui: &Ui, summary: ApplySummary) {
    ui.text(format!("Existing PG3D skins found: {}", summary.existing));
    ui.text(format!("New skins to add: {}", summary.added));
    ui.text(format!(
        "Already present (will not be duplicated): {}",
        summary.duplicates
    ));
}
