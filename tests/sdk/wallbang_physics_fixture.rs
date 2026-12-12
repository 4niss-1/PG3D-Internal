#![allow(dead_code)]
use std::{cell::RefCell, ffi::c_void, ptr};

const TYPES: [(&str, &str); 15] = [
    ("", "世一世丝三丅丗东丏"),
    ("", "PlayerDamageable"),
    ("", "Player_move_c"),
    ("Rilisoft", "PetEngine"),
    ("", "TurretController"),
    ("", "TurretControllerScene"),
    ("RilisoftBot", "BaseBot"),
    ("", "HitBox"),
    ("", "ZombiUpravlenie"),
    ("", "BotMovement"),
    ("", "DamageableObject"),
    ("", "DamageableObjectWithoutDeath"),
    ("", "BreakableObject"),
    ("", "DirectionalProjectileBarrier"),
    ("", "WeaponChargeShield"),
];

mod il2cpp {
    use super::*;
    pub type Object = *mut c_void;
    pub type Image = usize;
    pub type Method = usize;
    pub struct Il2CppApi {
        pub stride: Option<usize>,
        pub point: Option<usize>,
        pub distance: Option<usize>,
        pub missing_class: Option<usize>,
        pub missing_type: Option<usize>,
        pub missing_method: Option<Method>,
        pub game_missing: bool,
        pub collider: Option<usize>,
        pub protected: Option<usize>,
        pub exception_at: Option<usize>,
        pub queries: RefCell<Vec<usize>>,
    }
    impl Default for Il2CppApi {
        fn default() -> Self {
            Self {
                stride: Some(48),
                point: Some(16),
                distance: Some(44),
                missing_class: None,
                missing_type: None,
                missing_method: None,
                game_missing: false,
                collider: Some(100),
                protected: None,
                exception_at: None,
                queries: RefCell::new(Vec::new()),
            }
        }
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, image: Image, ns: &str, name: &str) -> Option<usize> {
            let class = match (image, ns, name) {
                (1, "UnityEngine", "RaycastHit") => 1,
                (2, "UnityEngine", "Component") => 2,
                (3, _, _) => TYPES.iter().position(|ty| *ty == (ns, name))? + 10,
                _ => panic!("unexpected class: {image} {ns} {name}"),
            };
            (self.missing_class != Some(class)).then_some(class)
        }
        pub fn value_size(&self, class: usize) -> Option<usize> {
            assert_eq!(class, 1);
            self.stride
        }
        pub fn field_offset(&self, class: usize, field: &str) -> Option<usize> {
            assert_eq!(class, 1);
            match field {
                "m_Point" => self.point,
                "m_Distance" => self.distance,
                _ => panic!("unexpected field"),
            }
        }
        pub fn method_with_signature(
            &self,
            class: usize,
            name: &str,
            parameters: &[&str],
        ) -> Option<Method> {
            let method = match (class, name, parameters) {
                (1, "get_collider", []) => 1,
                (2, "GetComponentInParent", ["System.Type", "System.Boolean"]) => 2,
                _ => panic!("wrong overload"),
            };
            (self.missing_method != Some(method)).then_some(method)
        }
        pub fn domain_get(&self) -> usize {
            4
        }
        pub fn find_image(&self, domain: usize, name: &str) -> Option<Image> {
            assert_eq!((domain, name), (4, "Assembly-CSharp"));
            (!self.game_missing).then_some(3)
        }
        pub fn reflection_type(&self, class: usize) -> Option<Object> {
            (self.missing_type != Some(class)).then_some(class as Object)
        }
        pub unsafe fn try_invoke(
            &self,
            method: Method,
            object: Object,
            args: &mut [Object],
        ) -> Option<Object> {
            assert!(!object.is_null());
            match method {
                1 => {
                    assert!(args.is_empty());
                    self.collider.map(|value| value as Object)
                }
                2 => {
                    assert_eq!(object as usize, 100);
                    assert_eq!(args.len(), 2);
                    assert!(unsafe { *args[1].cast::<bool>() });
                    let ty = args[0] as usize;
                    assert!((10..10 + TYPES.len()).contains(&ty));
                    self.queries.borrow_mut().push(ty);
                    if self.exception_at == Some(ty) {
                        None
                    } else if self.protected == Some(ty) {
                        Some(200 as Object)
                    } else {
                        Some(ptr::null_mut())
                    }
                }
                _ => panic!("unexpected method"),
            }
        }
    }
}
#[path = "../../src/sdk/unity/wallbang.rs"]
mod wallbang;
use il2cpp::Il2CppApi;
use wallbang::WallbangPhysics;

fn classify(api: &Il2CppApi) -> bool {
    let bindings = WallbangPhysics::resolve(api, 1, 2).unwrap();
    let mut hit = [0_u128; 4];
    unsafe { bindings.is_environment(api, hit.as_mut_ptr().cast()) }
}

#[test]
fn environment_requires_all_successful_negative_queries() {
    let api = Il2CppApi::default();
    assert!(classify(&api));
    assert_eq!(*api.queries.borrow(), (10..25).collect::<Vec<_>>());
}

#[test]
fn every_protected_root_and_every_query_exception_preserves_hit() {
    for ty in 10..25 {
        for exception in [false, true] {
            let api = Il2CppApi {
                protected: (!exception).then_some(ty),
                exception_at: exception.then_some(ty),
                ..Default::default()
            };
            assert!(!classify(&api), "type {ty}, exception {exception}");
            assert_eq!(api.queries.borrow().last(), Some(&ty));
        }
    }
}

#[test]
fn null_hit_null_collider_and_collider_exception_preserve_hit() {
    let api = Il2CppApi::default();
    let bindings = WallbangPhysics::resolve(&api, 1, 2).unwrap();
    assert!(!unsafe { bindings.is_environment(&api, ptr::null_mut()) });
    assert!(api.queries.borrow().is_empty());
    for collider in [None, Some(0)] {
        let api = Il2CppApi {
            collider,
            ..Default::default()
        };
        assert!(!classify(&api));
        assert!(api.queries.borrow().is_empty());
    }
}

#[test]
fn every_type_and_method_is_required() {
    for class in [1, 2].into_iter().chain(10..25) {
        let api = Il2CppApi {
            missing_class: Some(class),
            ..Default::default()
        };
        assert!(WallbangPhysics::resolve(&api, 1, 2).is_none());
    }
    for ty in 10..25 {
        let api = Il2CppApi {
            missing_type: Some(ty),
            ..Default::default()
        };
        assert!(WallbangPhysics::resolve(&api, 1, 2).is_none());
    }
    for method in 1..=2 {
        let api = Il2CppApi {
            missing_method: Some(method),
            ..Default::default()
        };
        assert!(WallbangPhysics::resolve(&api, 1, 2).is_none());
    }
    let api = Il2CppApi {
        game_missing: true,
        ..Default::default()
    };
    assert!(WallbangPhysics::resolve(&api, 1, 2).is_none());
}

#[test]
fn layout_is_dynamic_bounded_and_checked_for_underflow_overflow() {
    for (stride, point, distance, expected) in [
        (Some(48), Some(0), Some(28), Some(28)),
        (Some(64), Some(16), Some(76), Some(60)),
        (Some(32), Some(16), Some(44), Some(28)),
        (Some(32), Some(16), Some(45), None),
        (Some(48), Some(16), Some(15), None),
        (Some(64), Some(0), Some(usize::MAX), None),
        (Some(0), Some(0), Some(0), None),
        (Some(65), Some(0), Some(28), None),
        (None, Some(0), Some(28), None),
        (Some(48), None, Some(28), None),
        (Some(48), Some(0), None, None),
    ] {
        let api = Il2CppApi {
            stride,
            point,
            distance,
            ..Default::default()
        };
        let result = WallbangPhysics::resolve(&api, 1, 2);
        assert_eq!(result.as_ref().map(|b| b.distance_offset), expected);
        if let Some(bindings) = result {
            assert_eq!(Some(bindings.stride), stride);
        }
    }
}
