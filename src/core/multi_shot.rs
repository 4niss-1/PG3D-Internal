use std::cell::Cell;

thread_local! {
    static EMITTING: Cell<bool> = const { Cell::new(false) };
    static REPEATED_SHOT: Cell<bool> = const { Cell::new(false) };
}

pub struct EmissionScope {
    nested: bool,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl EmissionScope {
    pub fn enter() -> Self {
        Self {
            nested: EMITTING.replace(true),
            _thread: std::marker::PhantomData,
        }
    }

    pub fn outermost(&self) -> bool {
        !self.nested
    }
}

impl Drop for EmissionScope {
    fn drop(&mut self) {
        EMITTING.set(self.nested);
    }
}

pub struct RepeatedShotGuard {
    previous: bool,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl RepeatedShotGuard {
    pub fn enter() -> Self {
        Self {
            previous: REPEATED_SHOT.replace(true),
            _thread: std::marker::PhantomData,
        }
    }
}

impl Drop for RepeatedShotGuard {
    fn drop(&mut self) {
        REPEATED_SHOT.set(self.previous);
    }
}

pub fn is_repeated_shot() -> bool {
    REPEATED_SHOT.get()
}

/// Checks whether an additional configured shot is still valid.
///
/// This policy deliberately does not depend on the Aim profile: Multi Shot is
/// a weapon setting and should also work with the player's ordinary aim input.
pub fn repeat_eligible(
    count: usize,
    is_local_player: bool,
    is_alive: bool,
    has_ammo: bool,
    is_equipped_weapon: bool,
) -> bool {
    count > 1 && is_local_player && is_alive && has_ammo && is_equipped_weapon
}

/// Emit up to `count` synchronous shots, rechecking eligibility before each repeat.
pub fn dispatch_shots(
    enabled: bool,
    count: usize,
    mut can_repeat: impl FnMut() -> bool,
    mut emit: impl FnMut(),
) {
    let scope = EmissionScope::enter();
    emit();
    if enabled && scope.outermost() {
        for _ in 1..count.min(10) {
            if !can_repeat() {
                break;
            }
            let _repeat = RepeatedShotGuard::enter();
            emit();
        }
    }
}
