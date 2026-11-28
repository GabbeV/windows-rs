//! Render-only integration for mounted XAML elements.
use super::{Duration, Rc, native::bindings::*};
use windows_core::{Interface, Result};

/// A UI-thread handle to a mounted grid. Translation takes place after layout
/// and can be updated from a rendering callback without invalidating a view.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementMotion {
    element: Rc<UIElement>,
}

impl ElementMotion {
    pub(crate) fn new(element: &Grid) -> Result<Self> {
        Ok(Self {
            element: Rc::new(element.cast()?),
        })
    }

    pub fn set_translation(&self, x: f32, y: f32, z: f32) -> Result<()> {
        self.element.SetTranslation(Vector3 { x, y, z })
    }

    pub fn set_translation_transition(&self, duration: Option<Duration>) -> Result<()> {
        let transition = duration
            .map(|duration| -> Result<_> {
                let transition = Vector3Transition::new()?;
                let duration = windows_time::TimeSpan::try_from(duration).map_err(|_| {
                    windows_core::Error::from_hresult(windows_core::HRESULT(0x80070057u32 as i32))
                })?;
                transition.SetDuration(duration)?;
                Ok(transition)
            })
            .transpose()?;
        self.element.SetTranslationTransition(transition.as_ref())
    }

    /// Set the element's stacking order within its panel.
    pub fn set_z_index(&self, index: i32) -> Result<()> {
        Canvas::SetZIndex(self.element.as_ref(), index)
    }
}

/// A UI-thread subscription to WinUI's pre-render event.
#[must_use = "dropping this handle stops rendering callbacks"]
pub struct RenderingSubscription {
    _rendering: windows_core::EventRevoker,
    _thread: std::marker::PhantomData<Rc<()>>,
}

/// Run work at the start of a WinUI frame. Keep callbacks short, and drop the
/// subscription when updates are no longer needed.
pub fn subscribe_rendering(callback: impl Fn() + 'static) -> Result<RenderingSubscription> {
    Ok(RenderingSubscription {
        _rendering: CompositionTarget::Rendering(move |_, _| {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(&callback)).is_err() {
                std::process::abort();
            }
        })?,
        _thread: std::marker::PhantomData,
    })
}
