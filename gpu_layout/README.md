[← AmberLume](../README.md)

# gpu_layout

Resource data as it lies in GPU memory: plain `#[repr(C)]` + `Pod` types, one per element of a buffer the shaders read. No GPU API, no parsing, no transport format.

---

## Why

- **The bytes a shader reads.** Each type is the exact layout of a buffer element, padding included, so uploading one is copying its bytes, and bytes of the right layout are already these types. The crate says where the data lives, so the types carry no suffix: `Mesh`, `Submesh`, `Material`.
- **Copied as they are or built in place.** Data that points at nothing outside its resource goes to the GPU unchanged: the vertex streams `VertexPosition`, `VertexNormalTangent`, `VertexUv` and `MeshVertexSkin`, then `MeshBinding`, `SubmeshBounds`, `SkeletonBone`, `AnimationFrame`, and indices as plain `u32`. Records that hold offsets into shared buffers or ids of other resources are built by a backend from what the allocator and the stores gave it: `Mesh`, `Submesh`, `Skeleton`, `Animation`, `Material`. Records of a frame are built by the renderer's features: `Entity` and `CullingView` on the CPU from the snapshot, `DrawIndexedIndirectCommand` and `DrawSubmesh` on the GPU.
- **Relative inside a resource.** Indices count from the first vertex of their submesh, the bone indices of `MeshVertexSkin` from the first `MeshBinding` of the mesh, the parent of a `SkeletonBone` from the first bone of its skeleton. Absolute offsets live only in the records a backend builds, so the rest does not change with where it lands.
- **Little-endian only.** Data is copied as it lies in memory, so a big-endian target fails to build.
- **No foreign types.** `Material::flags` holds the alpha mode as `Material::FLAG_ALPHA_*`; whoever builds the record turns its own alpha mode into a flag. The crate depends only on `math` and `bytemuck`.

---

## How

| Group | Types |
|---|---|
| `mesh` | `Mesh`, `Submesh`, `SubmeshBounds`, `MeshBinding` |
| `vertex` | `VertexPosition`, `VertexNormalTangent`, `VertexUv`, `MeshVertexSkin` |
| `material` | `Material` |
| `skeleton` | `Skeleton`, `SkeletonBone` |
| `animation` | `Animation`, `AnimationFrame` |
| `entity` | `Entity` |
| `camera` | `Camera`: the view-projection of the frame's camera and its inverse, the position, the near and far planes |
| `scene` | `Scene`: the sun of the frame, its direction, color and intensity, and the time of the frame in seconds |
| `culling` | `CullingView`: the six planes of a view's frustum |
| `draw` | `DrawIndexedIndirectCommand`, `DrawSubmesh`: one draw of one submesh by one entity |

```rust
let flags = match alpha_mode {
    AlphaMode::OPAQUE => Material::FLAG_ALPHA_OPAQUE,
    AlphaMode::MASK => Material::FLAG_ALPHA_MASK,
    AlphaMode::BLEND => Material::FLAG_ALPHA_BLEND,
    AlphaMode { value } => unreachable!("Unknown alpha mode {}", value),
};

let record = Material::create(base_color, roughness, metallic, flags, alpha_cutoff, color, normal, orm);

let bytes: &[u8] = bytemuck::bytes_of(&record);

let positions: &[VertexPosition] = bytemuck::cast_slice(stream);
```

- A slot nothing has written yet holds `Mesh::EMPTY`, `Skeleton::EMPTY`, `Animation::EMPTY` or `Material::DEFAULT`.
- Mesh slot `Mesh::DEFAULT_INDEX` is never handed out: the mesh store starts after it. An entity without a mesh of the new store points there and draws nothing.
- `CullingView::create(view_projection)` takes the planes from the rows of the view-projection, as legacy does: left, right, bottom, top, then the two depth planes, each divided by the length of its normal. With reverse-z the row `z` is the far plane and `w - z` the near one; the test needs both, not which is which.
- The shaders declare the same structs: changing a type here changes them too. For the new renderer they are in `assets/shaders/gpu_layout.slang`, which its shaders import by a relative path; the builder compiles only `.shader` files, so the crate gets no manifest of its own.
- `assets/shaders/bindless.slang` declares the arrays of the bindless set the RHI binds at set 0: `samplers` and `comparison_samplers` at binding 0, `textures`, `uint_textures` and `texture_arrays` at binding 1 (the first places are the textures of the store, by id), and the storage images by format at binding 2 (`storage_images_r16f`, `storage_images_rgba16f`, `storage_images_r32ui`), as legacy `bindings.slang` did. A shader indexes them with the indices push constants carry; an index that differs within a draw goes through `NonUniformResourceIndex`.
- `assets/shaders/math.slang` holds the math the shaders of several features share: the constants `PI`, `TWO_PI`, `GOLDEN_RATIO` and `GOLDEN_ANGLE`, `inverse` of a 3×3 matrix, and `normal_matrix`, which moves a normal by a transform (the cofactors of its 3×3 part, with the sign of its handedness), as legacy `math.slang` has it. It lies here, beside the other modules every feature imports, so that no feature imports from the folder of another: [`main_feature`](../features/main/README.md) and [`depth_prepass_feature`](../features/depth_prepass/README.md) both take `normal_matrix` from it.
