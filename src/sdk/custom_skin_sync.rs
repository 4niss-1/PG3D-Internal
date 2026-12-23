//! Native bridge to the game's own custom-skin progress updater.
//! It only submits an existing local custom-skin record; it does not construct
//! network requests or bypass the game's normal progress/account checks.

use crate::il2cpp::{Il2CppApi, Image, Method};
use crate::sdk::custom_skin_request::CustomSkinSyncRequest;

pub struct CustomSkinSyncSdk {
    instance_getter: Method,
    update_custom_skin: Method,
}

unsafe impl Send for CustomSkinSyncSdk {}
unsafe impl Sync for CustomSkinSyncSdk {}

impl CustomSkinSyncSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let Some(updater) = api.class_from_name(game_image, "Progress", "万丐丆丈丝丈丗专丅")
        else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: Progress.万丐丆丈丝丈丗专丅 class".into()
            });
            return None;
        };

        // Current game-revision SDK declaration: static ProgressUpdater 一世丝东丒与丗且丘().
        let Some(instance_getter) = api.method_with_signature(updater, "一世丝东丒与丗且丘", &[])
        else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: static zero-argument ProgressUpdater singleton accessor 一世丝东丒与丗且丘".into()
            });
            return None;
        };

        // Exact declaration in the current game-revision SDK (line 1993):
        // internal void 丂丈丁与丐三三丏与(long, string, string).
        let Some(update_custom_skin) = api.method_with_signature(
            updater,
            "丂丈丁与丐三三丏与",
            &["System.Int64", "System.String", "System.String"],
        ) else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: exact updater method 丂丈丁与丐三三丏与(System.Int64, System.String, System.String)".into()
            });
            return None;
        };

        let Some(instance_static) = api.method_is_static(instance_getter) else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding validation failed: could not read static flag for ProgressUpdater singleton accessor"
                    .into()
            });
            return None;
        };
        if !instance_static {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding validation failed: ProgressUpdater singleton accessor is not static"
                    .into()
            });
            return None;
        }

        let Some(updater_static) = api.method_is_static(update_custom_skin) else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding validation failed: could not read static flag for custom-skin updater"
                    .into()
            });
            return None;
        };
        if updater_static {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding validation failed: custom-skin updater unexpectedly static"
                    .into()
            });
            return None;
        }

        crate::core::diagnostics::record_event(|| {
            "[sdk.custom_skin_sync] current-revision ProgressUpdater singleton and custom-skin updater bindings resolved".into()
        });

        Some(Self {
            instance_getter,
            update_custom_skin,
        })
    }

    /// Submit one existing local skin to the game's own progress command queue.
    /// A successful return means the managed method ran without throwing; it is
    /// not proof that the server accepted the command or that the UI now shows a cloud icon.
    pub fn sync_custom_skin(
        &self,
        api: &Il2CppApi,
        request: &CustomSkinSyncRequest,
    ) -> Result<(), String> {
        let mut no_args = [];
        crate::core::diagnostics::record_event(|| {
            "[sdk.custom_skin_sync] invoking ProgressUpdater singleton accessor".into()
        });
        let instance =
            unsafe { api.try_invoke(self.instance_getter, std::ptr::null_mut(), &mut no_args) }
                .ok_or_else(|| {
                    "ProgressUpdater singleton accessor threw an exception.".to_owned()
                })?;
        if instance.is_null() {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] singleton accessor returned null".into()
            });
            return Err("ProgressUpdater singleton accessor returned null.".to_owned());
        }
        crate::core::diagnostics::record_event(|| {
            "[sdk.custom_skin_sync] singleton accessor returned a non-null instance".into()
        });

        let name_object = api
            .new_string(&request.name)
            .ok_or_else(|| "Could not allocate the managed skin name.".to_owned())?;
        let name_handle = api
            .retain_object(name_object)
            .ok_or_else(|| "Could not root the managed skin name.".to_owned())?;

        let skin_object = match api.new_string(&request.skin) {
            Some(value) => value,
            None => {
                api.release_object(name_handle);
                return Err("Could not allocate the managed skin data.".to_owned());
            }
        };
        let skin_handle = match api.retain_object(skin_object) {
            Some(value) => value,
            None => {
                api.release_object(name_handle);
                return Err("Could not root the managed skin data.".to_owned());
            }
        };

        let Some(name) = api.retained_object(name_handle) else {
            api.release_object(skin_handle);
            api.release_object(name_handle);
            return Err("The managed skin name handle became invalid.".to_owned());
        };
        let Some(skin) = api.retained_object(skin_handle) else {
            api.release_object(skin_handle);
            api.release_object(name_handle);
            return Err("The managed skin data handle became invalid.".to_owned());
        };

        let mut id = request.id;
        // IL2CPP runtime_invoke expects reference-type arguments as the
        // managed object pointer itself; value types are passed by address.
        let mut args = [
            (&mut id as *mut i64).cast(),
            name,
            skin,
        ];
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk.custom_skin_sync] invoking exact game updater; id={} name_bytes={} skin_bytes={}",
                id,
                request.name.len(),
                request.skin.len()
            )
        });
        let submitted = unsafe { api.invoke_checked(self.update_custom_skin, instance, &mut args) };
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk.custom_skin_sync] game updater returned; managed_exception={}",
                !submitted
            )
        });
        api.release_object(skin_handle);
        api.release_object(name_handle);

        if !submitted {
            return Err("The game's custom-skin progress method threw an exception.".to_owned());
        }
        Ok(())
    }
}
