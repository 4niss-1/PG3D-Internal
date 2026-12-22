//! Native bridge to the game's own custom-skin progress updater.
//! It only submits an existing local custom-skin record; it does not construct
//! network requests or bypass the game's normal progress/account checks.

use crate::il2cpp::{Il2CppApi, Image, Method, Object};
use crate::sdk::custom_skin_request::CustomSkinSyncRequest;

pub struct CustomSkinSyncSdk {
    instance_getter: Method,
    initialized_getter: Method,
    update_custom_skin: Method,
}

unsafe impl Send for CustomSkinSyncSdk {}
unsafe impl Sync for CustomSkinSyncSdk {}

impl CustomSkinSyncSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let Some(updater) = api.class_from_name(game_image, "Progress", "万丐丆丈丝丈丗专丅") else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: Progress.万丐丆丈丝丈丗专丅 class"
                    .into()
            });
            return None;
        };

        let Some(instance_getter) =
            api.method_with_signature(updater, "get_三丄丌丛丏丅与丗丏", &[])
        else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: zero-argument Instance getter"
                    .into()
            });
            return None;
        };

        let Some(initialized_getter) =
            api.method_with_signature(updater, "get_丘丆且丝丙丛丗七丙", &[])
        else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: zero-argument progress-ready getter"
                    .into()
            });
            return None;
        };

        let Some(update_custom_skin) = api.unique_method_with_signature(
            updater,
            &["System.Int64", "System.String", "System.String"],
        ) else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.custom_skin_sync] binding missing: unique updater overload with (System.Int64, System.String, System.String); no match or ambiguous overload"
                    .into()
            });
            return None;
        };

        for (label, method, expected_static) in [
            ("Instance getter", instance_getter, true),
            ("progress-ready getter", initialized_getter, false),
            ("custom-skin updater", update_custom_skin, false),
        ] {
            let Some(actual_static) = api.method_is_static(method) else {
                crate::core::diagnostics::record_event(|| {
                    format!(
                        "[sdk.custom_skin_sync] binding validation failed: could not read static flag for {label}"
                    )
                });
                return None;
            };
            if actual_static != expected_static {
                crate::core::diagnostics::record_event(|| {
                    format!(
                        "[sdk.custom_skin_sync] binding validation failed: {label} static={actual_static}, expected static={expected_static}"
                    )
                });
                return None;
            }
        }

        crate::core::diagnostics::record_event(|| {
            "[sdk.custom_skin_sync] all ProgressUpdater bindings resolved".into()
        });

        Some(Self {
            instance_getter,
            initialized_getter,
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
        let instance =
            unsafe { api.try_invoke(self.instance_getter, std::ptr::null_mut(), &mut no_args) }
                .ok_or_else(|| "ProgressUpdater.Instance threw an exception.".to_owned())?;
        if instance.is_null() {
            return Err("ProgressUpdater.Instance is unavailable.".to_owned());
        }

        let initialized =
            unsafe { api.try_invoke(self.initialized_getter, instance, &mut no_args) }
                .ok_or_else(|| "Could not read the game's progress-ready state.".to_owned())?;
        let initialized = unsafe { api.unbox::<bool>(initialized) }
            .ok_or_else(|| "The progress-ready state was not a Boolean value.".to_owned())?;
        if !initialized {
            return Err("The game's progress system is not initialized yet.".to_owned());
        }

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

        let Some(mut name) = api.retained_object(name_handle) else {
            api.release_object(skin_handle);
            api.release_object(name_handle);
            return Err("The managed skin name handle became invalid.".to_owned());
        };
        let Some(mut skin) = api.retained_object(skin_handle) else {
            api.release_object(skin_handle);
            api.release_object(name_handle);
            return Err("The managed skin data handle became invalid.".to_owned());
        };

        let mut id = request.id;
        let mut args = [
            (&mut id as *mut i64).cast(),
            (&mut name as *mut Object).cast(),
            (&mut skin as *mut Object).cast(),
        ];
        let submitted = unsafe { api.invoke_checked(self.update_custom_skin, instance, &mut args) };
        api.release_object(skin_handle);
        api.release_object(name_handle);

        if !submitted {
            return Err("The game's custom-skin progress method threw an exception.".to_owned());
        }
        Ok(())
    }
}
