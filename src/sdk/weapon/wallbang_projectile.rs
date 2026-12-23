use crate::il2cpp::{GcHandle, Il2CppApi, Image, Object};
use crate::memory;
use std::ffi::c_void;

pub type FnRocketWallbangCallback = unsafe extern "C" fn(Object, Object, *const c_void);

/// Scoped native impact behavior only; this does not change physical collision.
pub struct RocketWallbangBindings {
    /// OnCollisionEnter, OnTriggerEnter, OnTriggerStay, OnTriggerExit.
    pub callback_ptrs: [Option<*mut c_void>; 4],
    owner: usize,
    settings: usize,
    through_walls: usize,
}

impl RocketWallbangBindings {
    pub(super) fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let rocket = api.class_from_name(image, "", "Rocket")?;
        let settings = api.class_from_name(image, "", "RocketSettings")?;
        let callback_ptrs = [
            ("OnCollisionEnter", "UnityEngine.Collision"),
            ("OnTriggerEnter", "UnityEngine.Collider"),
            ("OnTriggerStay", "UnityEngine.Collider"),
            ("OnTriggerExit", "UnityEngine.Collider"),
        ]
        .map(|(name, parameter)| {
            let method = api.method_with_signature_and_kind(
                rocket,
                name,
                &[parameter],
                "System.Void",
                false,
            )?;
            api.method_pointer(method).filter(|ptr| !ptr.is_null())
        });
        Some(Self {
            callback_ptrs,
            owner: api.field_offset(rocket, "与不丏且丞丗七丌不")?,
            settings: api.field_offset_by_type(rocket, "RocketSettings")?,
            through_walls: api.field_offset(settings, "throughWalls")?,
        })
    }

    pub fn owner(&self, rocket: Object) -> Option<Object> {
        if rocket.is_null() {
            return None;
        }
        let owner = unsafe { memory::read::<Object>(rocket as usize + self.owner) };
        (!owner.is_null()).then_some(owner)
    }

    pub fn begin<'a>(
        &'a self,
        api: &'a Il2CppApi,
        rocket: Object,
        local_player: Object,
    ) -> Option<RocketWallbangScope<'a>> {
        if local_player.is_null() || self.owner(rocket) != Some(local_player) {
            return None;
        }
        let settings = unsafe { memory::read::<Object>(rocket as usize + self.settings) };
        if settings.is_null() {
            return None;
        }
        let handle = api.retain_object(settings)?;
        let previous = unsafe { memory::read::<u8>(settings as usize + self.through_walls) };
        unsafe { memory::write(settings as usize + self.through_walls, 1_u8) };
        Some(RocketWallbangScope {
            api,
            handle,
            through_walls: self.through_walls,
            previous,
            _thread: std::marker::PhantomData,
        })
    }
}

pub struct RocketWallbangScope<'a> {
    api: &'a Il2CppApi,
    handle: GcHandle,
    through_walls: usize,
    previous: u8,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Drop for RocketWallbangScope<'_> {
    fn drop(&mut self) {
        // Pool reset or settings selection can replace Rocket.settings during
        // the original call. Restore the retained component, never re-read it.
        if let Some(settings) = self.api.retained_object(self.handle) {
            unsafe { memory::write(settings as usize + self.through_walls, self.previous) };
        }
        self.api.release_object(self.handle);
    }
}
