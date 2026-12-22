# Vendored wgpu-hal 30.0.2

This is wgpu-hal 30.0.2 from crates.io (MIT OR Apache-2.0, see `LICENSE.MIT`,
`LICENSE.APACHE` and upstream at https://github.com/gfx-rs/wgpu) with one fix in
`src/dx12/pipeline_desc.rs`. Only `Cargo.lock` and `.cargo-ok` were left out.

Why: D3D12 pipeline state stream subobjects start at pointer alignment
(`alignas(void*)` in `d3d12.h`): 8 bytes on 64-bit, 4 bytes on 32-bit Windows.
wgpu-hal always padded them to 8 bytes. On `i686-pc-windows-msvc` D3D12 then
read padding as subobject types, `CreatePipelineState` failed with
`E_INVALIDARG`, and Frostpane panicked at every start.

What changed: `RenderPipelineStateStream::add_object` aligns the start of each
subobject to `align_of::<*const c_void>()` instead of 8. 64-bit builds produce
the same bytes as before. The rest of the file needs no change on 32-bit: the
type tag is 32 bits wide on both, and the subobject data is copied with the
size and alignment of the real D3D12 types.

This is the same change as upstream PR
https://github.com/gfx-rs/wgpu/pull/11071 (issue #11520). No published release
has it: 30.0.2 is the last 30.x, and 31.0.1 still aligns to 8 (egui-wgpu 0.37
needs wgpu 30 anyway).

Remove the `[patch.crates-io]` entry in the workspace `Cargo.toml` and this
directory once Frostpane uses a wgpu release with the fix.
