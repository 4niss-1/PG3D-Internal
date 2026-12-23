use crate::il2cpp::{GcHandle, Il2CppApi, Image, Object};
use crate::memory;
use std::ffi::c_void;

pub struct RocketMultiShotBindings {
    pub move_next_ptr: *mut c_void,
    owner: usize,
    state: usize,
    weapon: usize,
    count: usize,
    interval: usize,
    launch_delay: usize,
}

impl RocketMultiShotBindings {
    pub(super) fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let player = api.class_from_name(image, "", "Player_move_c")?;
        let iterator = api.nested_class(player, "丗丈丌东丁且业丂丛")?;
        let weapon = api.class_from_name(image, "", "WeaponSounds")?;
        Some(Self {
            move_next_ptr: api.method_pointer(api.method_with_signature_and_kind(
                iterator,
                "MoveNext",
                &[],
                "System.Boolean",
                false,
            )?)?,
            owner: api.field_offset(iterator, "<>4__this")?,
            state: api.field_offset(iterator, "<>1__state")?,
            weapon: api.field_offset(iterator, "<_curWeaponSounds>5__3")?,
            count: api.field_offset(weapon, "countInSeriaBazooka")?,
            interval: api.field_offset(weapon, "stepTimeInSeriaBazooka")?,
            launch_delay: api.field_offset(weapon, "bazookaDelay")?,
        })
    }

    pub fn context(&self, iterator: Object) -> Option<(Object, Option<Object>, i32)> {
        if iterator.is_null() {
            return None;
        }
        let base = iterator as usize;
        let owner = unsafe { memory::read::<Object>(base + self.owner) };
        let weapon = unsafe { memory::read::<Object>(base + self.weapon) };
        let state = unsafe { memory::read::<i32>(base + self.state) };
        (!owner.is_null()).then_some((owner, (!weapon.is_null()).then_some(weapon), state))
    }

    pub fn begin<'a>(
        &'a self,
        api: &'a Il2CppApi,
        weapon: Object,
        state: i32,
        multiplier: usize,
    ) -> Option<RocketMultiShotScope<'a>> {
        if weapon.is_null() || !matches!(state, 0..=2) || !(2..=10).contains(&multiplier) {
            return None;
        }
        let base = weapon as usize;
        let count = unsafe { memory::read::<i32>(base + self.count) };
        let multiplied = multiplied_count(count, multiplier)?;
        let interval = unsafe { memory::read::<f32>(base + self.interval) };
        let launch_delay = unsafe { memory::read::<f32>(base + self.launch_delay) };
        if state == 0 && launch_delay > 0.0 {
            return None;
        }
        let handle = api.retain_object(weapon)?;
        unsafe {
            memory::write(base + self.count, multiplied);
            memory::write(base + self.interval, 0.0_f32);
            memory::write(base + self.launch_delay, 0.0_f32);
        }
        Some(RocketMultiShotScope {
            bindings: self,
            api,
            handle,
            count,
            interval,
            launch_delay,
            _main_thread: std::marker::PhantomData,
        })
    }
}

fn multiplied_count(count: i32, multiplier: usize) -> Option<i32> {
    (1..=32)
        .contains(&count)
        .then(|| count.saturating_mul(multiplier.min(10) as i32))
}

pub struct RocketMultiShotScope<'a> {
    bindings: &'a RocketMultiShotBindings,
    api: &'a Il2CppApi,
    handle: GcHandle,
    count: i32,
    interval: f32,
    launch_delay: f32,
    _main_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for RocketMultiShotScope<'_> {
    fn drop(&mut self) {
        if let Some(weapon) = self.api.retained_object(self.handle) {
            let base = weapon as usize;
            unsafe {
                memory::write(base + self.bindings.count, self.count);
                memory::write(base + self.bindings.interval, self.interval);
                memory::write(base + self.bindings.launch_delay, self.launch_delay);
            }
        }
        self.api.release_object(self.handle);
    }
}
