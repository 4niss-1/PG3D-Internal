//! Executes the production SDK preparation against UI fixtures.
#![allow(dead_code)]
use std::{cell::RefCell, ffi::c_void, mem::offset_of};
type Object = *mut c_void;
type Image = usize;
type Method = usize;
#[repr(C)]
struct Node {
    refs: [Object; 8],
    selected: bool,
    interact: bool,
    active: bool,
}
impl Node {
    fn new() -> Box<Self> {
        Box::new(Self {
            refs: [std::ptr::null_mut(); 8],
            selected: false,
            interact: true,
            active: true,
        })
    }
    fn ptr(&mut self) -> Object {
        (self as *mut Self).cast()
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read_unaligned() }
    }
}
mod maps {
    use super::*;
    pub fn reference(object: Object, offset: Option<usize>) -> Option<Object> {
        if object.is_null() {
            return None;
        }
        let value = unsafe { memory::read::<Object>(object as usize + offset?) };
        (!value.is_null()).then_some(value)
    }
}
struct Il2CppApi {
    events: RefCell<Vec<&'static str>>,
    fail_click: bool,
}
impl Il2CppApi {
    fn class_from_name(&self, _: Image, _: &str, _: &str) -> Option<usize> {
        Some(1)
    }
    fn field_offset(&self, _: usize, name: &str) -> Option<usize> {
        Some(match name {
            "selectModeView" => 0,
            "_leaderboardTabController" => 8,
            "_twoTabsContainer" => 16,
            "_threeTabsContainer" => 24,
            "_leaderboardInitialize" => 32,
            "_leaderboardView" => 40,
            "_collectFirstMatchRewardOverlay" => 48,
            "randomPickCard" => 56,
            "selected" => offset_of!(Node, selected),
            "canInteract" => offset_of!(Node, interact),
            _ => return None,
        })
    }
    fn method_with_signature_and_kind(
        &self,
        class: usize,
        name: &str,
        parameters: &[&str],
        _: &str,
        _: bool,
    ) -> Option<Method> {
        self.method_with_signature(class, name, parameters)
    }
    fn method_with_signature(&self, _: usize, name: &str, _: &[&str]) -> Option<Method> {
        Some(match name {
            "U_ShowSelectModeView" => 1,
            "Hide" => 2,
            "U_OnClick" => 3,
            "U_CollectFirstMatchReward" => 4,
            _ => return None,
        })
    }
    unsafe fn invoke_checked(&self, method: Method, object: Object, _: &mut [Object]) -> bool {
        let node = unsafe { &mut *object.cast::<Node>() };
        match method {
            1 => {
                self.events.borrow_mut().push("open");
                unsafe {
                    (*node.refs[0].cast::<Node>()).active = true;
                }
            }
            2 => {
                self.events.borrow_mut().push("hide");
                node.active = false;
            }
            3 => {
                self.events.borrow_mut().push("random");
                if self.fail_click {
                    return false;
                }
                node.selected = true;
            }
            4 => self.events.borrow_mut().push("collect"),
            _ => return false,
        }
        true
    }
}
struct UnitySdk;
impl UnitySdk {
    fn component_game_object(&self, _: &Il2CppApi, o: Object) -> Option<Object> {
        (!o.is_null()).then_some(o)
    }
    fn game_object_active_in_hierarchy(&self, _: &Il2CppApi, o: Object) -> Option<bool> {
        Some(unsafe { (*o.cast::<Node>()).active })
    }
}
#[path = "../../src/sdk/automation/tournament.rs"]
mod tournament;
struct Fixture {
    root: Box<Node>,
    selector: Box<Node>,
    card: Box<Node>,
    controller: Box<Node>,
    panel: Box<Node>,
    init: Box<Node>,
    view: Box<Node>,
    overlay: Box<Node>,
}
impl Fixture {
    fn new(reward: bool) -> Self {
        let mut f = Self {
            root: Node::new(),
            selector: Node::new(),
            card: Node::new(),
            controller: Node::new(),
            panel: Node::new(),
            init: Node::new(),
            view: Node::new(),
            overlay: Node::new(),
        };
        f.root.refs[0] = f.selector.ptr();
        f.root.refs[1] = f.controller.ptr();
        f.controller.refs[2] = f.panel.ptr();
        f.panel.refs[4] = f.init.ptr();
        f.init.refs[5] = f.view.ptr();
        f.view.refs[6] = f.overlay.ptr();
        f.selector.refs[7] = f.card.ptr();
        f.selector.active = false;
        f.overlay.active = reward;
        f
    }
}
#[test]
fn reward_blocks_preparation_until_overlay_disappears() {
    let mut f = Fixture::new(true);
    let api = Il2CppApi {
        events: RefCell::default(),
        fail_click: false,
    };
    let sdk = tournament::TournamentSdk::resolve(&api, 0).unwrap();
    assert!(!sdk.prepare(&api, &UnitySdk, f.root.ptr()));
    assert_eq!(*api.events.borrow(), ["collect"]);
    f.overlay.active = false;
    api.events.borrow_mut().clear();
    assert!(sdk.prepare(&api, &UnitySdk, f.root.ptr()));
    assert_eq!(*api.events.borrow(), ["open", "random", "hide"]);
    assert!(f.card.selected);
    assert!(!f.selector.active);
}
#[test]
fn failed_or_disabled_card_never_completes_preparation() {
    let mut f = Fixture::new(false);
    let api = Il2CppApi {
        events: RefCell::default(),
        fail_click: true,
    };
    let sdk = tournament::TournamentSdk::resolve(&api, 0).unwrap();
    assert!(!sdk.prepare(&api, &UnitySdk, f.root.ptr()));
    assert!(!api.events.borrow().contains(&"hide"));
    f.card.interact = false;
    api.events.borrow_mut().clear();
    assert!(!sdk.prepare(&api, &UnitySdk, f.root.ptr()));
    assert!(api.events.borrow().is_empty());
}
#[test]
fn hidden_tournament_does_not_claim_or_change_selection() {
    let mut f = Fixture::new(true);
    f.root.active = false;
    let api = Il2CppApi {
        events: RefCell::default(),
        fail_click: false,
    };
    let sdk = tournament::TournamentSdk::resolve(&api, 0).unwrap();
    assert!(!sdk.prepare(&api, &UnitySdk, f.root.ptr()));
    assert!(api.events.borrow().is_empty());
}
