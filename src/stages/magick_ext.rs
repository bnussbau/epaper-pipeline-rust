use magick_rust::{bindings, magick_wand_genesis, DitherMethod, MagickWand};
use std::mem::{align_of, size_of};
use std::sync::Once;

static GENESIS: Once = Once::new();

/// `MagickWandGenesis`, once per process. Safe to call around every entry point.
pub fn ensure_genesis() {
    GENESIS.call_once(magick_wand_genesis);
}

/// `MagickRemapImage`. The safe `magick_rust` API does not expose it.
///
/// # Safety
/// `image` and `palette` must be live wands. The call mutates `image`.
pub fn remap_image(
    image: &MagickWand,
    palette: &MagickWand,
    method: DitherMethod,
) -> Result<(), String> {
    ensure_genesis();
    let status = unsafe { bindings::MagickRemapImage(wand_ptr(image), wand_ptr(palette), method) };
    if status == bindings::MagickBooleanType::MagickTrue {
        Ok(())
    } else {
        Err(image
            .get_exception()
            .map(|(message, _)| message)
            .unwrap_or_else(|_| "MagickRemapImage failed".to_owned()))
    }
}

/// `MagickWand` stores a single ImageMagick pointer and keeps `as_ptr` crate-private.
fn wand_ptr(wand: &MagickWand) -> *mut bindings::MagickWand {
    const {
        assert!(size_of::<MagickWand>() == size_of::<*mut bindings::MagickWand>());
        assert!(align_of::<MagickWand>() == align_of::<*mut bindings::MagickWand>());
    }
    unsafe { std::ptr::read(std::ptr::from_ref(wand).cast()) }
}
