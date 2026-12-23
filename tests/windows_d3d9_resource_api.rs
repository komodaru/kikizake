//! Native smoke coverage for Direct3D 9 resource, texture, volume and surface objects.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    Box3d, ClassicFixture, ComPtr, D3DFMT_A8R8G8B8, D3DFMT_X8R8G8B8, D3DPOOL_MANAGED,
    D3DPOOL_SYSTEMMEM, D3DTEXF_LINEAR, Guid, HResult, IID_IDIRECT3DTEXTURE9,
    IID_IDIRECT3DVOLUMETEXTURE9, LockedBox, LockedRect, Rect, SurfaceDesc, VolumeDesc,
    classic_fixture, create_cube_texture, create_offscreen_plain_surface, create_state_block,
    create_texture, create_volume_texture, vtable_method,
};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr;

type ObjectGetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type SetPrivateData =
    unsafe extern "system" fn(*mut c_void, *const Guid, *const c_void, u32, u32) -> HResult;
type GetPrivateData =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut c_void, *mut u32) -> HResult;
type FreePrivateData = unsafe extern "system" fn(*mut c_void, *const Guid) -> HResult;
type SetPriority = unsafe extern "system" fn(*mut c_void, u32) -> u32;
type GetPriority = unsafe extern "system" fn(*mut c_void) -> u32;
type VoidNoArgs = unsafe extern "system" fn(*mut c_void);
type GetType = unsafe extern "system" fn(*mut c_void) -> u32;
type SetLod = unsafe extern "system" fn(*mut c_void, u32) -> u32;
type GetLod = unsafe extern "system" fn(*mut c_void) -> u32;
type GetLevelCount = unsafe extern "system" fn(*mut c_void) -> u32;
type SetAutoGenFilterType = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type GetAutoGenFilterType = unsafe extern "system" fn(*mut c_void) -> u32;
type TextureGetLevelDesc = unsafe extern "system" fn(*mut c_void, u32, *mut SurfaceDesc) -> HResult;
type VolumeTextureGetLevelDesc =
    unsafe extern "system" fn(*mut c_void, u32, *mut VolumeDesc) -> HResult;
type GetSurfaceLevel = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type GetCubeMapSurface =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> HResult;
type GetVolumeLevel = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type TextureLockRect =
    unsafe extern "system" fn(*mut c_void, u32, *mut LockedRect, *const Rect, u32) -> HResult;
type TextureUnlockRect = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type CubeLockRect =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut LockedRect, *const Rect, u32) -> HResult;
type CubeUnlockRect = unsafe extern "system" fn(*mut c_void, u32, u32) -> HResult;
type AddDirtyRect = unsafe extern "system" fn(*mut c_void, *const Rect) -> HResult;
type CubeAddDirtyRect = unsafe extern "system" fn(*mut c_void, u32, *const Rect) -> HResult;
type VolumeTextureLockBox =
    unsafe extern "system" fn(*mut c_void, u32, *mut LockedBox, *const Box3d, u32) -> HResult;
type VolumeTextureUnlockBox = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type AddDirtyBox = unsafe extern "system" fn(*mut c_void, *const Box3d) -> HResult;
type GetContainer =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type VolumeGetDesc = unsafe extern "system" fn(*mut c_void, *mut VolumeDesc) -> HResult;
type VolumeLockBox =
    unsafe extern "system" fn(*mut c_void, *mut LockedBox, *const Box3d, u32) -> HResult;
type SurfaceGetDc = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type SurfaceReleaseDc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;

const PRIVATE_DATA_GUID: Guid = Guid {
    data1: 0x6b69_6b61,
    data2: 0x7a65,
    data3: 0x4444,
    data4: [0x39, 0x00, 0x72, 0x65, 0x73, 0x6f, 0x75, 0x72],
};

const D3DRTYPE_SURFACE: u32 = 1;
const D3DRTYPE_VOLUME: u32 = 2;
const D3DRTYPE_TEXTURE: u32 = 3;
const D3DRTYPE_VOLUMETEXTURE: u32 = 4;
const D3DRTYPE_CUBETEXTURE: u32 = 5;
const D3DCUBEMAP_FACE_POSITIVE_X: u32 = 0;
const D3DSBT_ALL: u32 = 1;

fn fixture_or_skip(test: &str) -> Option<ClassicFixture> {
    match classic_fixture() {
        Ok(fixture) => Some(fixture),
        Err(reason) => {
            eprintln!("skipped {test}: Direct3D 9 fixture is unavailable: {reason:?}");
            None
        }
    }
}

fn assert_layouts() {
    assert_eq!(size_of::<Guid>(), 16);
    assert_eq!(size_of::<SurfaceDesc>(), 32);
    assert_eq!(offset_of!(SurfaceDesc, height), 28);
    assert_eq!(size_of::<VolumeDesc>(), 28);
    assert_eq!(offset_of!(VolumeDesc, depth), 24);
    assert_eq!(size_of::<Rect>(), 16);
    assert_eq!(size_of::<Box3d>(), 24);
    assert_eq!(offset_of!(Box3d, back), 20);
}

unsafe fn resource_round_trip(resource: *mut c_void, device: *mut c_void, expected_type: u32) {
    // IDirect3DResource9::GetDevice is slot 3.
    // SAFETY: resource is live and output receives one device reference.
    let get_device: ObjectGetDevice = unsafe { vtable_method(resource, 3) };
    let mut parent = ComPtr::null();
    // SAFETY: parent is a valid COM output location.
    let hr = unsafe { get_device(resource, parent.as_mut_ptr()) };
    assert_eq!(hr, 0, "IDirect3DResource9::GetDevice failed: {hr:#010x}");
    assert_eq!(
        parent.as_ptr(),
        device,
        "resource returned a different device"
    );

    // Private-data methods are slots 4, 5, and 6.
    // SAFETY: the GUID is static and the byte slice outlives the call.
    let set_private_data: SetPrivateData = unsafe { vtable_method(resource, 4) };
    let data = [0x6b_u8, 0x7a, 0x39, 0x21];
    // SAFETY: resource is live; flags zero stores the bytes by value.
    let hr = unsafe {
        set_private_data(
            resource,
            &PRIVATE_DATA_GUID,
            data.as_ptr().cast(),
            data.len() as u32,
            0,
        )
    };
    assert_eq!(hr, 0, "SetPrivateData failed: {hr:#010x}");

    // SAFETY: resource is live and output/size are writable.
    let get_private_data: GetPrivateData = unsafe { vtable_method(resource, 5) };
    let mut actual = [0_u8; 4];
    let mut actual_size = actual.len() as u32;
    // SAFETY: actual has room for the four bytes stored above.
    let hr = unsafe {
        get_private_data(
            resource,
            &PRIVATE_DATA_GUID,
            actual.as_mut_ptr().cast(),
            &mut actual_size,
        )
    };
    assert_eq!(hr, 0, "GetPrivateData failed: {hr:#010x}");
    assert_eq!(actual_size as usize, data.len());
    assert_eq!(actual, data);

    // SAFETY: the same static GUID identifies the data stored above.
    let free_private_data: FreePrivateData = unsafe { vtable_method(resource, 6) };
    // SAFETY: freeing the tag once is valid.
    let hr = unsafe { free_private_data(resource, &PRIVATE_DATA_GUID) };
    assert_eq!(hr, 0, "FreePrivateData failed: {hr:#010x}");

    // Priority and preload are slots 7, 8, and 9. Managed resources expose a
    // priority; for other resource kinds the runtime still defines the calls.
    // SAFETY: resource is live.
    let set_priority: SetPriority = unsafe { vtable_method(resource, 7) };
    // SAFETY: resource is live; priority one is a valid small nonzero priority.
    let old_priority = unsafe { set_priority(resource, 1) };
    assert_eq!(
        old_priority, 0,
        "initial resource priority was {old_priority}"
    );
    // SAFETY: resource is live.
    let get_priority: GetPriority = unsafe { vtable_method(resource, 8) };
    // SAFETY: resource is live.
    let priority = unsafe { get_priority(resource) };
    assert_eq!(priority, 1, "resource priority did not round-trip");
    // SAFETY: PreLoad takes only a live resource interface.
    let preload: VoidNoArgs = unsafe { vtable_method(resource, 9) };
    // SAFETY: same live resource.
    unsafe { preload(resource) };

    // IDirect3DResource9::GetType is slot 10.
    // SAFETY: resource is live.
    let get_type: GetType = unsafe { vtable_method(resource, 10) };
    // SAFETY: resource is live.
    let resource_type = unsafe { get_type(resource) };
    assert_eq!(resource_type, expected_type);
}

unsafe fn base_texture_round_trip(texture: *mut c_void) {
    // IDirect3DBaseTexture9 LOD methods are slots 11 and 12.
    // SAFETY: texture is live.
    let set_lod: SetLod = unsafe { vtable_method(texture, 11) };
    // SAFETY: level one exists in the three-level managed texture fixture.
    let old_lod = unsafe { set_lod(texture, 1) };
    assert_eq!(old_lod, 0, "initial texture LOD was {old_lod}");
    // SAFETY: texture is live.
    let get_lod: GetLod = unsafe { vtable_method(texture, 12) };
    // SAFETY: texture is live.
    let lod = unsafe { get_lod(texture) };
    assert_eq!(lod, 1, "texture LOD did not round-trip");

    // SAFETY: texture is live.
    let get_level_count: GetLevelCount = unsafe { vtable_method(texture, 13) };
    // SAFETY: texture is live.
    let levels = unsafe { get_level_count(texture) };
    assert!(levels >= 2, "mipmap fixture reported only {levels} levels");

    // Autogenerated-mipmap methods are no-ops without D3DUSAGE_AUTOGENMIPMAP,
    // but d3d9.h still defines their results for every base texture.
    // SAFETY: texture is live and D3DTEXF_LINEAR is a valid filter enum.
    let set_filter: SetAutoGenFilterType = unsafe { vtable_method(texture, 14) };
    // SAFETY: same live texture.
    let hr = unsafe { set_filter(texture, D3DTEXF_LINEAR) };
    assert_eq!(hr, 0, "SetAutoGenFilterType failed: {hr:#010x}");
    // SAFETY: texture is live.
    let get_filter: GetAutoGenFilterType = unsafe { vtable_method(texture, 15) };
    // SAFETY: texture is live.
    let filter = unsafe { get_filter(texture) };
    assert!(
        filter == D3DTEXF_LINEAR || filter == 1,
        "GetAutoGenFilterType returned unexpected filter {filter}"
    );
    // SAFETY: GenerateMipSubLevels takes only a live base-texture interface.
    let generate: VoidNoArgs = unsafe { vtable_method(texture, 16) };
    // SAFETY: same live texture.
    unsafe { generate(texture) };
}

#[test]
fn d3d9_texture_resource_private_data_mipmaps_levels_and_dirty_rects() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("texture resource test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: device is live and these are valid managed-texture parameters.
    let (hr, texture) =
        unsafe { create_texture(device, 4, 4, 3, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED) };
    assert_eq!(hr, 0, "CreateTexture failed: {hr:#010x}");
    assert!(!texture.is_null());
    let texture_ptr = texture.as_ptr();

    // SAFETY: texture and device are live for the duration of these calls.
    unsafe { resource_round_trip(texture_ptr, device, D3DRTYPE_TEXTURE) };
    // SAFETY: texture is live.
    unsafe { base_texture_round_trip(texture_ptr) };

    // IDirect3DTexture9::GetLevelDesc/GetSurfaceLevel are slots 17 and 18.
    // SAFETY: texture is live and desc is writable.
    let get_level_desc: TextureGetLevelDesc = unsafe { vtable_method(texture_ptr, 17) };
    let mut desc = SurfaceDesc::default();
    // SAFETY: level zero exists.
    let hr = unsafe { get_level_desc(texture_ptr, 0, &mut desc) };
    assert_eq!(hr, 0, "IDirect3DTexture9::GetLevelDesc failed: {hr:#010x}");
    assert_eq!((desc.width, desc.height), (4, 4));
    assert_eq!(desc.pool, D3DPOOL_MANAGED);

    // SAFETY: texture is live and level receives a surface reference.
    let get_surface_level: GetSurfaceLevel = unsafe { vtable_method(texture_ptr, 18) };
    let mut level = ComPtr::null();
    // SAFETY: level one exists in the three-level texture.
    let hr = unsafe { get_surface_level(texture_ptr, 1, level.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetSurfaceLevel(1) failed: {hr:#010x}");
    assert!(!level.is_null());

    // IDirect3DSurface9::GetContainer is slot 11 on the level object.
    // SAFETY: level is a live texture surface and output receives the container.
    let get_container: GetContainer = unsafe { vtable_method(level.as_ptr(), 11) };
    let mut container = ComPtr::null();
    // SAFETY: the IID is IDirect3DTexture9's documented interface identifier.
    let hr = unsafe {
        get_container(
            level.as_ptr(),
            &IID_IDIRECT3DTEXTURE9,
            container.as_mut_ptr(),
        )
    };
    assert_eq!(hr, 0, "IDirect3DSurface9::GetContainer failed: {hr:#010x}");
    assert!(
        !container.is_null(),
        "texture level returned no texture container"
    );

    // IDirect3DSurface9::GetType (inherited IDirect3DResource9 slot 10)
    // distinguishes the level as a surface resource.
    // SAFETY: level is live.
    let get_surface_type: GetType = unsafe { vtable_method(level.as_ptr(), 10) };
    // SAFETY: level is live.
    let surface_type = unsafe { get_surface_type(level.as_ptr()) };
    assert_eq!(surface_type, D3DRTYPE_SURFACE);

    // IDirect3DTexture9::LockRect/UnlockRect are slots 19 and 20.
    // SAFETY: texture is live.
    let lock_rect: TextureLockRect = unsafe { vtable_method(texture_ptr, 19) };
    // SAFETY: same live texture.
    let unlock_rect: TextureUnlockRect = unsafe { vtable_method(texture_ptr, 20) };
    let mut locked = LockedRect::default();
    // SAFETY: null rect locks the full level; managed textures are lockable.
    let hr = unsafe { lock_rect(texture_ptr, 0, &mut locked, ptr::null(), 0) };
    assert_eq!(hr, 0, "IDirect3DTexture9::LockRect failed: {hr:#010x}");
    assert!(
        !locked.bits.is_null(),
        "texture LockRect returned null bits"
    );
    assert!(
        locked.pitch >= 16,
        "texture LockRect pitch was {}",
        locked.pitch
    );
    // SAFETY: level zero is locked exactly once above.
    let hr = unsafe { unlock_rect(texture_ptr, 0) };
    assert_eq!(hr, 0, "IDirect3DTexture9::UnlockRect failed: {hr:#010x}");

    // IDirect3DTexture9::AddDirtyRect is slot 21.
    // SAFETY: texture is live.
    let add_dirty_rect: AddDirtyRect = unsafe { vtable_method(texture_ptr, 21) };
    let dirty = Rect {
        left: 0,
        top: 0,
        right: 1,
        bottom: 1,
    };
    // SAFETY: dirty names a rectangle inside the managed texture.
    let hr = unsafe { add_dirty_rect(texture_ptr, &dirty) };
    assert_eq!(hr, 0, "IDirect3DTexture9::AddDirtyRect failed: {hr:#010x}");
}

#[test]
fn d3d9_cube_texture_faces_levels_locking_and_dirty_rects() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("cube texture test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: device is live and these are valid managed cube-texture parameters.
    let (hr, cube) =
        unsafe { create_cube_texture(device, 4, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED) };
    assert_eq!(hr, 0, "CreateCubeTexture failed: {hr:#010x}");
    assert!(!cube.is_null());
    let cube_ptr = cube.as_ptr();

    // SAFETY: cube is live for the resource calls.
    unsafe { resource_round_trip(cube_ptr, device, D3DRTYPE_CUBETEXTURE) };

    // IDirect3DCubeTexture9::GetLevelDesc is slot 17.
    // SAFETY: cube is live and desc is writable.
    let get_level_desc: TextureGetLevelDesc = unsafe { vtable_method(cube_ptr, 17) };
    let mut desc = SurfaceDesc::default();
    // SAFETY: level zero exists.
    let hr = unsafe { get_level_desc(cube_ptr, 0, &mut desc) };
    assert_eq!(
        hr, 0,
        "IDirect3DCubeTexture9::GetLevelDesc failed: {hr:#010x}"
    );
    assert_eq!((desc.width, desc.height), (4, 4));

    // GetCubeMapSurface is slot 18; face zero is D3DCUBEMAP_FACE_POSITIVE_X.
    // SAFETY: output receives one surface reference.
    let get_face: GetCubeMapSurface = unsafe { vtable_method(cube_ptr, 18) };
    let mut face = ComPtr::null();
    // SAFETY: positive-X level zero exists.
    let hr = unsafe { get_face(cube_ptr, D3DCUBEMAP_FACE_POSITIVE_X, 0, face.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetCubeMapSurface failed: {hr:#010x}");
    assert!(!face.is_null());

    // LockRect/UnlockRect are slots 19 and 20 with a leading cube-face argument.
    // SAFETY: cube is live.
    let lock_rect: CubeLockRect = unsafe { vtable_method(cube_ptr, 19) };
    // SAFETY: same live cube texture.
    let unlock_rect: CubeUnlockRect = unsafe { vtable_method(cube_ptr, 20) };
    let mut locked = LockedRect::default();
    // SAFETY: positive-X level zero exists and null rect selects the full face.
    let hr = unsafe {
        lock_rect(
            cube_ptr,
            D3DCUBEMAP_FACE_POSITIVE_X,
            0,
            &mut locked,
            ptr::null(),
            0,
        )
    };
    assert_eq!(hr, 0, "IDirect3DCubeTexture9::LockRect failed: {hr:#010x}");
    assert!(!locked.bits.is_null());
    // SAFETY: that face/level pair is locked exactly once above.
    let hr = unsafe { unlock_rect(cube_ptr, D3DCUBEMAP_FACE_POSITIVE_X, 0) };
    assert_eq!(
        hr, 0,
        "IDirect3DCubeTexture9::UnlockRect failed: {hr:#010x}"
    );

    // IDirect3DCubeTexture9::AddDirtyRect is slot 21.
    // SAFETY: cube is live.
    let add_dirty_rect: CubeAddDirtyRect = unsafe { vtable_method(cube_ptr, 21) };
    let dirty = Rect {
        left: 0,
        top: 0,
        right: 2,
        bottom: 2,
    };
    // SAFETY: the dirty rectangle is inside the positive-X face.
    let hr = unsafe { add_dirty_rect(cube_ptr, D3DCUBEMAP_FACE_POSITIVE_X, &dirty) };
    assert_eq!(
        hr, 0,
        "IDirect3DCubeTexture9::AddDirtyRect failed: {hr:#010x}"
    );
}

#[test]
fn d3d9_volume_texture_volumes_locking_containers_and_private_data() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("volume texture test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: device is live and these are valid managed volume-texture parameters.
    let (hr, volume_texture) =
        unsafe { create_volume_texture(device, 4, 4, 2, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED) };
    if hr == 0x8876_086c_u32 as HResult {
        eprintln!("skipped volume texture test: driver does not support managed volume textures");
        return;
    }
    assert_eq!(hr, 0, "CreateVolumeTexture failed: {hr:#010x}");
    assert!(!volume_texture.is_null());
    let volume_texture_ptr = volume_texture.as_ptr();

    // SAFETY: volume texture is live for the resource calls.
    unsafe { resource_round_trip(volume_texture_ptr, device, D3DRTYPE_VOLUMETEXTURE) };

    // IDirect3DVolumeTexture9::GetLevelDesc/GetVolumeLevel are slots 17 and 18.
    // SAFETY: texture is live and desc is writable.
    let get_level_desc: VolumeTextureGetLevelDesc =
        unsafe { vtable_method(volume_texture_ptr, 17) };
    let mut desc = VolumeDesc::default();
    // SAFETY: level zero exists.
    let hr = unsafe { get_level_desc(volume_texture_ptr, 0, &mut desc) };
    assert_eq!(
        hr, 0,
        "IDirect3DVolumeTexture9::GetLevelDesc failed: {hr:#010x}"
    );
    assert_eq!((desc.width, desc.height, desc.depth), (4, 4, 2));

    // SAFETY: volume output receives one reference.
    let get_volume_level: GetVolumeLevel = unsafe { vtable_method(volume_texture_ptr, 18) };
    let mut volume = ComPtr::null();
    // SAFETY: level zero exists.
    let hr = unsafe { get_volume_level(volume_texture_ptr, 0, volume.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetVolumeLevel failed: {hr:#010x}");
    assert!(!volume.is_null());

    // Texture-level LockBox/UnlockBox are slots 19 and 20.
    // SAFETY: texture is live.
    let lock_texture_box: VolumeTextureLockBox = unsafe { vtable_method(volume_texture_ptr, 19) };
    // SAFETY: same live volume texture.
    let unlock_texture_box: VolumeTextureUnlockBox =
        unsafe { vtable_method(volume_texture_ptr, 20) };
    let mut locked = LockedBox::default();
    // Windows 9x-era volume locking accepts a null box for the full level;
    // even an exact full-size explicit box is rejected by current d3d9.dll.
    // SAFETY: null selects the entire level of this managed volume texture.
    let hr = unsafe { lock_texture_box(volume_texture_ptr, 0, &mut locked, ptr::null(), 0) };
    assert_eq!(hr, 0, "IDirect3DVolumeTexture9::LockBox failed: {hr:#010x}");
    assert!(!locked.bits.is_null());
    // SAFETY: level zero is locked exactly once above.
    let hr = unsafe { unlock_texture_box(volume_texture_ptr, 0) };
    assert_eq!(
        hr, 0,
        "IDirect3DVolumeTexture9::UnlockBox failed: {hr:#010x}"
    );

    // IDirect3DVolumeTexture9::AddDirtyBox is slot 21.
    // SAFETY: texture is live.
    let add_dirty_box: AddDirtyBox = unsafe { vtable_method(volume_texture_ptr, 21) };
    // SAFETY: null marks the whole managed volume texture dirty.
    let hr = unsafe { add_dirty_box(volume_texture_ptr, ptr::null()) };
    assert_eq!(
        hr, 0,
        "IDirect3DVolumeTexture9::AddDirtyBox failed: {hr:#010x}"
    );

    let volume_ptr = volume.as_ptr();
    // IDirect3DVolume9 duplicates the resource-style methods at slots 3-6 even
    // though it does not inherit IDirect3DResource9 in d3d9.h.
    // SAFETY: volume is live.
    let get_device: ObjectGetDevice = unsafe { vtable_method(volume_ptr, 3) };
    let mut parent = ComPtr::null();
    // SAFETY: output receives one device reference.
    let hr = unsafe { get_device(volume_ptr, parent.as_mut_ptr()) };
    assert_eq!(hr, 0, "IDirect3DVolume9::GetDevice failed: {hr:#010x}");
    assert_eq!(parent.as_ptr(), device);

    // SAFETY: the private-data GUID is static and the byte slice outlives the call.
    let set_private_data: SetPrivateData = unsafe { vtable_method(volume_ptr, 4) };
    let data = [0x76_u8, 0x6f, 0x6c, 0x39];
    // SAFETY: flags zero stores bytes by value.
    let hr = unsafe {
        set_private_data(
            volume_ptr,
            &PRIVATE_DATA_GUID,
            data.as_ptr().cast(),
            data.len() as u32,
            0,
        )
    };
    assert_eq!(hr, 0, "IDirect3DVolume9::SetPrivateData failed: {hr:#010x}");
    // SAFETY: volume and outputs are live/writable.
    let get_private_data: GetPrivateData = unsafe { vtable_method(volume_ptr, 5) };
    let mut actual = [0_u8; 4];
    let mut actual_size = actual.len() as u32;
    // SAFETY: actual has room for the stored bytes.
    let hr = unsafe {
        get_private_data(
            volume_ptr,
            &PRIVATE_DATA_GUID,
            actual.as_mut_ptr().cast(),
            &mut actual_size,
        )
    };
    assert_eq!(hr, 0, "IDirect3DVolume9::GetPrivateData failed: {hr:#010x}");
    assert_eq!(actual, data);
    // SAFETY: the tag stored above is freed once.
    let free_private_data: FreePrivateData = unsafe { vtable_method(volume_ptr, 6) };
    // SAFETY: same live volume.
    let hr = unsafe { free_private_data(volume_ptr, &PRIVATE_DATA_GUID) };
    assert_eq!(
        hr, 0,
        "IDirect3DVolume9::FreePrivateData failed: {hr:#010x}"
    );

    // IDirect3DVolume9::GetContainer/GetDesc are slots 7 and 8.
    // SAFETY: output receives the parent volume texture when the IID matches.
    let get_container: GetContainer = unsafe { vtable_method(volume_ptr, 7) };
    let mut container = ComPtr::null();
    // SAFETY: IID_IDIRECT3DVOLUMETEXTURE9 is the documented parent interface.
    let hr = unsafe {
        get_container(
            volume_ptr,
            &IID_IDIRECT3DVOLUMETEXTURE9,
            container.as_mut_ptr(),
        )
    };
    assert_eq!(hr, 0, "IDirect3DVolume9::GetContainer failed: {hr:#010x}");
    assert!(!container.is_null());

    // SAFETY: volume is live and desc is writable.
    let get_volume_desc: VolumeGetDesc = unsafe { vtable_method(volume_ptr, 8) };
    let mut volume_desc = VolumeDesc::default();
    // SAFETY: volume is live.
    let hr = unsafe { get_volume_desc(volume_ptr, &mut volume_desc) };
    assert_eq!(hr, 0, "IDirect3DVolume9::GetDesc failed: {hr:#010x}");
    assert_eq!(
        (volume_desc.width, volume_desc.height, volume_desc.depth),
        (4, 4, 2)
    );
    assert_eq!(volume_desc.resource_type, D3DRTYPE_VOLUME);

    // IDirect3DVolume9::LockBox/UnlockBox are slots 9 and 10.
    // SAFETY: volume is live.
    let lock_volume_box: VolumeLockBox = unsafe { vtable_method(volume_ptr, 9) };
    // SAFETY: same live volume.
    let unlock_volume_box: VoidNoArgs = unsafe { vtable_method(volume_ptr, 10) };
    let mut volume_locked = LockedBox::default();
    // SAFETY: null selects the full volume; no conflicting lock is open.
    let hr = unsafe { lock_volume_box(volume_ptr, &mut volume_locked, ptr::null(), 0) };
    assert_eq!(hr, 0, "IDirect3DVolume9::LockBox failed: {hr:#010x}");
    assert!(!volume_locked.bits.is_null());
    // SAFETY: the volume is locked exactly once above.
    unsafe { unlock_volume_box(volume_ptr) };
}

#[test]
fn d3d9_surface_dc_and_state_block_device_round_trip() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("surface DC test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: X8R8G8B8 is one of the formats documented as valid for GetDC.
    let (hr, surface) =
        unsafe { create_offscreen_plain_surface(device, 2, 2, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "CreateOffscreenPlainSurface failed: {hr:#010x}");
    assert!(!surface.is_null());

    // IDirect3DSurface9::GetDC/ReleaseDC are slots 15 and 16.
    // SAFETY: surface is live and dc receives the implicit-lock device context.
    let get_dc: SurfaceGetDc = unsafe { vtable_method(surface.as_ptr(), 15) };
    // SAFETY: same live surface.
    let release_dc: SurfaceReleaseDc = unsafe { vtable_method(surface.as_ptr(), 16) };
    let mut dc = ptr::null_mut();
    // SAFETY: the surface is unlocked and this is its only outstanding DC request.
    let hr = unsafe { get_dc(surface.as_ptr(), &mut dc) };
    assert_eq!(hr, 0, "IDirect3DSurface9::GetDC failed: {hr:#010x}");
    assert!(!dc.is_null(), "GetDC returned a null device context");
    // SAFETY: dc is the outstanding context returned immediately above.
    let hr = unsafe { release_dc(surface.as_ptr(), dc) };
    assert_eq!(hr, 0, "IDirect3DSurface9::ReleaseDC failed: {hr:#010x}");

    // IDirect3DStateBlock9::GetDevice is slot 3. CreateStateBlock type ALL is a
    // documented state-block type and needs no recorded state.
    // SAFETY: device is live.
    let (hr, state_block) = unsafe { create_state_block(device, D3DSBT_ALL) };
    assert_eq!(hr, 0, "CreateStateBlock failed: {hr:#010x}");
    assert!(!state_block.is_null());
    // SAFETY: state block is live and output receives one device reference.
    let get_device: ObjectGetDevice = unsafe { vtable_method(state_block.as_ptr(), 3) };
    let mut parent = ComPtr::null();
    // SAFETY: output is a valid COM interface location.
    let hr = unsafe { get_device(state_block.as_ptr(), parent.as_mut_ptr()) };
    assert_eq!(hr, 0, "IDirect3DStateBlock9::GetDevice failed: {hr:#010x}");
    assert_eq!(parent.as_ptr(), device);
}
