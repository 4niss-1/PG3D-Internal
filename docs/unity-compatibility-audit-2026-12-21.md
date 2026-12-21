# Unity compatibility audit — 2026-12-21

This is a metadata-only comparison of the shared Unity wrappers in PG3D-Internal against the refreshed PG3D-SDK `game-revision-update` snapshot. No source implementations, feature behavior, RVAs, or runtime bindings were changed by this audit.

## Verified managed declarations

The following APIs used by `src/sdk/unity/mod.rs`, `src/sdk/unity/scene.rs`, `src/sdk/unity/animation.rs`, `src/sdk/unity/rendering.rs`, and `src/sdk/camera.rs` are present in the refreshed dump with matching method names and argument counts:

- Component / GameObject: `get_transform`, `get_gameObject`, `get_layer`, `SetActive(bool)`, `get_activeSelf`, `get_activeInHierarchy`, and `GetComponentsInternal(Type, bool, bool, bool, bool, object)`.
- Transform: position/rotation/local-position/local-rotation getters and setters, `get_parent`, `get_localToWorldMatrix`, and `get_worldToLocalMatrix`.
- Screen / Camera: `Screen.get_height`, `Camera.get_main`, `get_allCameras`, `get_orthographic`, `get_fieldOfView`, `set_fieldOfView(float)`, `get_cullingMask`, `set_cullingMask(int)`, `WorldToScreenPoint(Vector3)`, and private `FireOnPreCull(Camera)`.
- Time / physics: `get_deltaTime`, `get_fixedDeltaTime`, `get_frameCount`, `Collider.get_bounds`, `CharacterController.get_isGrounded`, `CharacterController.Move(Vector3)`, `Rigidbody.get_mass`, and `Rigidbody.get_useGravity`.
- Animation: `Behaviour.get_enabled` / `set_enabled(bool)`, Animator culling mode, parameters, runtime controller, `StringToHash(string)`, and `AnimatorControllerParameter.get_name`.
- Rendering: Renderer enabled/shadow-casting/shared-material accessors, `GetPropertyBlock(MaterialPropertyBlock)`, Material shader/main-texture accessors, `Mesh.get_subMeshCount`, `MeshFilter.get_sharedMesh`, `SkinnedMeshRenderer.BakeMesh(Mesh)`, `Graphics.DrawMesh` with the existing 12-parameter overload, `Object.Destroy(object)`, and the Mesh / MaterialPropertyBlock parameterless constructors.
- Text: `TextMesh.get_text` is present in `UnityEngine.TextRenderingModule`.

These are managed declaration matches only. They do not prove the native ABI, the selected overload at runtime, or the behavior of the game.

## Rendering compatibility issues found

The optional effect-renderer resolver in `src/sdk/weapon_visual/mod.rs` currently requests `BakeMesh` with three arguments for ParticleSystemRenderer, TrailRenderer, and LineRenderer.

The refreshed metadata shows:

- ParticleSystemRenderer has three-argument overloads, including both a legacy `bool` overload and an options-enum overload. Name-plus-arity lookup is ambiguous; the caller currently passes a 32-bit zero intended as the options enum.
- TrailRenderer exposes one- and two-argument `BakeMesh` overloads, not a three-argument overload.
- LineRenderer exposes one- and two-argument `BakeMesh` overloads, not a three-argument overload.

Consequently, the existing three-argument lookup cannot resolve TrailRenderer or LineRenderer, and the ParticleSystemRenderer lookup needs exact parameter-type verification. This audit records the issue but deliberately does not change the implementation.

## Scope and validation limits

- No feature modules were removed, rewritten, or behaviorally changed.
- No game-specific native addresses were inferred from managed metadata.
- This audit does not establish live runtime compatibility.
- The existing application binding revision remains pinned to its previous binary until its individual contracts are reviewed.
- The refreshed SDK itself passed its 14 Python tests and regenerated-reference check, covering 23,768 published declaration files and 563,309 declarations.

For any future implementation change, first verify the exact managed signature and native ABI, then test the behavior separately in the target runtime.
