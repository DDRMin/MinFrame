//! UI Automation uses copies of visible controls. COM clients never borrow player/UI state.
use player_core::ui::*;
use std::sync::{Arc, Mutex, MutexGuard};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::ClientToScreen,
        System::{Com::SAFEARRAY, Ole::*, Variant::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub const INVOKE: u32 = WM_APP + 8;
pub const FOCUS: u32 = WM_APP + 9;
pub const RANGE: u32 = WM_APP + 10;

#[derive(Clone)]
struct Item {
    id: usize,
    action: Action,
    label: String,
    kind: UIA_CONTROLTYPE_ID,
    rect: UiaRect,
    value: f64,
    focused: bool,
}
#[derive(Default)]
struct Snapshot {
    items: Vec<Item>,
    hwnd: usize,
    serial: usize,
    rect: UiaRect,
    menu: Option<Menu>,
    current: usize,
}
#[derive(Clone, Default)]
pub struct Access(Arc<Mutex<Snapshot>>);
impl Access {
    fn lock(&self) -> MutexGuard<'_, Snapshot> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn connect(&self, h: HWND) {
        self.lock().hwnd = h.0 as usize
    }
    pub fn disconnect(&self, h: HWND) {
        self.lock().hwnd = 0;
        // SAFETY: stop serving this HWND before destruction. Retained clients see a closed snapshot.
        unsafe {
            UiaReturnRawElementProvider(h, WPARAM(0), LPARAM(0), None);
        }
    }
    pub fn object(&self, h: HWND, w: WPARAM, l: LPARAM) -> LRESULT {
        let provider: IRawElementProviderSimple = self.node(0).into();
        // SAFETY: this provider owns an Arc. No borrow of the window survives this call.
        unsafe { UiaReturnRawElementProvider(h, w, l, &provider) }
    }
    fn node(&self, id: usize) -> Provider {
        Provider {
            tree: self.clone(),
            id,
        }
    }
    pub fn action(&self, id: usize) -> Option<Action> {
        self.lock()
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.action)
    }
    pub fn update(&self, h: HWND, u: &Ui, s: f32) {
        let mut origin = POINT::default();
        let mut client = RECT::default();
        // SAFETY: this UI thread owns the window. Only coordinates enter the snapshot.
        unsafe {
            if !ClientToScreen(h, &mut origin).as_bool() || GetClientRect(h, &mut client).is_err() {
                return;
            }
        }
        let mut state = self.lock();
        let menu = u.popup.as_ref().map(|p| p.menu);
        let same = state.menu == menu && state.current == u.current;
        state.menu = menu;
        state.current = u.current;
        state.rect = UiaRect {
            left: origin.x as f64,
            top: origin.y as f64,
            width: client.right as f64,
            height: client.bottom as f64,
        };
        let old = std::mem::take(&mut state.items);
        let mut focus = None;
        for n in u.frame.focusables() {
            let Some(action) = n.action else { continue };
            let old_item = old.iter().find(|v| same && v.action == action);
            let id = if let Some(item) = old_item {
                item.id
            } else {
                state.serial += 1;
                state.serial
            };
            let mut label = n.label.clone();
            if action == Action::Parent && matches!(menu, Some(Menu::Conflict(..))) {
                // Announce both commands and their context before offering a destructive choice.
                for n in u
                    .frame
                    .panels
                    .iter()
                    .filter(|p| p.kind == Kind::Popup)
                    .flat_map(|p| &p.nodes)
                    .take(4)
                {
                    if let Face::Row(value) = &n.face {
                        label.push_str(&format!(", {} {value}", n.label))
                    }
                }
            }
            let (kind, value) = match &n.face {
                Face::Slider(v, ..) => (UIA_SliderControlTypeId, *v as f64 * 100.),
                Face::Settings(Widget::Level(k)) => {
                    (UIA_SliderControlTypeId, u.a.level(*k) as f64 * 100.)
                }
                Face::Settings(_) | Face::Track => {
                    if n.selected {
                        label.push_str(", selected")
                    } else if matches!(n.face, Face::Settings(Widget::Switch(..))) {
                        label.push_str(", off")
                    }
                    (UIA_ButtonControlTypeId, 0.)
                }
                Face::Row(v) => {
                    if !v.is_empty() && v != "›" {
                        label.push_str(&format!(", {v}"))
                    }
                    if n.selected {
                        label.push_str(", selected")
                    }
                    (UIA_MenuItemControlTypeId, 0.)
                }
                _ => (UIA_ButtonControlTypeId, 0.),
            };
            let r = n.rect;
            let rect = UiaRect {
                left: (origin.x as f32 + r.x * s) as f64,
                top: (origin.y as f32 + r.y * s) as f64,
                width: (r.w * s) as f64,
                height: (r.h * s) as f64,
            };
            let focused = u.focus == Some(action);
            if focused && !old_item.is_some_and(|v| v.focused) {
                focus = Some(id)
            }
            state.items.push(Item {
                id,
                action,
                label,
                kind,
                rect,
                value,
                focused,
            })
        }
        drop(state);
        // SAFETY: event delivery can reenter us. No lock is held across UIA calls.
        unsafe {
            if let Some(id) = focus
                && UiaClientsAreListening().as_bool()
            {
                let el: IRawElementProviderSimple = self.node(id).into();
                let _ = UiaRaiseAutomationEvent(&el, UIA_AutomationFocusChangedEventId);
            }
        }
    }
}
#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot,
    IInvokeProvider,
    IRangeValueProvider
)]
struct Provider {
    tree: Access,
    id: usize,
}

fn unavailable() -> Error {
    Error::from_hresult(HRESULT(UIA_E_ELEMENTNOTAVAILABLE as i32))
}
impl Provider {
    fn state(&self) -> Result<MutexGuard<'_, Snapshot>> {
        let state = self.tree.lock();
        if state.hwnd == 0 || self.id != 0 && !state.items.iter().any(|i| i.id == self.id) {
            return Err(unavailable());
        }
        Ok(state)
    }
    fn item(&self) -> Result<Item> {
        self.state()?
            .items
            .iter()
            .find(|i| i.id == self.id)
            .cloned()
            .ok_or_else(unavailable)
    }
    fn post(&self, message: u32, value: isize) -> Result<()> {
        let state = self.state()?;
        // SAFETY: lock serializes disconnect, asynchronous message contains only a checked ID and number.
        unsafe {
            PostMessageW(
                Some(HWND(state.hwnd as *mut _)),
                message,
                WPARAM(self.id),
                LPARAM(value),
            )
        }
    }
}
impl IRawElementProviderSimple_Impl for Provider_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider)
    }
    fn GetPatternProvider(&self, pattern: UIA_PATTERN_ID) -> Result<IUnknown> {
        if self.id != 0 {
            let slider = self.item()?.action.slider();
            if slider && pattern == UIA_RangeValuePatternId {
                return self.to_interface::<IRangeValueProvider>().cast();
            }
            if !slider && pattern == UIA_InvokePatternId {
                return self.to_interface::<IInvokeProvider>().cast();
            }
        }
        Err(Error::from_hresult(E_NOINTERFACE))
    }
    fn GetPropertyValue(&self, id: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let state = self.state()?;
        let item = state.items.iter().find(|v| v.id == self.id);
        Ok(if id == UIA_NamePropertyId {
            VARIANT::from(item.map_or("MinFrame", |v| v.label.as_str()))
        } else if id == UIA_ControlTypePropertyId {
            VARIANT::from(item.map_or(UIA_WindowControlTypeId, |v| v.kind).0)
        } else if id == UIA_IsKeyboardFocusablePropertyId
            || id == UIA_IsEnabledPropertyId
            || id == UIA_IsControlElementPropertyId
            || id == UIA_IsContentElementPropertyId
        {
            VARIANT::from(true)
        } else if id == UIA_HasKeyboardFocusPropertyId {
            VARIANT::from(item.is_some_and(|v| v.focused))
        } else {
            VARIANT::default()
        })
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        if self.id != 0 {
            return Err(Error::from_hresult(E_NOTIMPL));
        }
        let token = self.state()?.hwnd;
        // SAFETY: opaque window identity copied under lock. UIA validates the handle.
        unsafe { UiaHostProviderFromHwnd(HWND(token as *mut _)) }
    }
}
impl IRawElementProviderFragment_Impl for Provider_Impl {
    fn Navigate(&self, d: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let state = self.state()?;
        let list = &state.items;
        let id = if self.id == 0 {
            if d == NavigateDirection_FirstChild {
                list.first()
            } else if d == NavigateDirection_LastChild {
                list.last()
            } else {
                None
            }
            .map(|v| v.id)
        } else if d == NavigateDirection_Parent {
            Some(0)
        } else {
            let i = list
                .iter()
                .position(|v| v.id == self.id)
                .ok_or_else(unavailable)?;
            if d == NavigateDirection_NextSibling {
                list.get(i + 1)
            } else if d == NavigateDirection_PreviousSibling && i > 0 {
                list.get(i - 1)
            } else {
                None
            }
            .map(|v| v.id)
        };
        id.map(|i| self.tree.node(i).into())
            .ok_or_else(|| Error::from_hresult(S_FALSE))
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        if self.id == 0 {
            return Ok(std::ptr::null_mut());
        }
        // SAFETY: two VT_I4 elements, transferred to UIA on success. Free on partial failure.
        unsafe {
            let a = SafeArrayCreateVector(VT_I4, 0, 2);
            if a.is_null() {
                return Err(Error::from_hresult(E_OUTOFMEMORY));
            }
            for (i, n) in [UiaAppendRuntimeId as i32, self.id as i32]
                .iter()
                .enumerate()
            {
                if let Err(e) = SafeArrayPutElement(a, &(i as i32), std::ptr::from_ref(n).cast()) {
                    let _ = SafeArrayDestroy(a);
                    return Err(e);
                }
            }
            Ok(a)
        }
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        if self.id == 0 {
            Ok(self.state()?.rect)
        } else {
            Ok(self.item()?.rect)
        }
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        self.post(FOCUS, 0)
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(self.tree.node(0).into())
    }
}
impl IRawElementProviderFragmentRoot_Impl for Provider_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let id = self
            .state()?
            .items
            .iter()
            .rev()
            .find(|item| {
                let r = item.rect;
                x >= r.left && x < r.left + r.width && y >= r.top && y < r.top + r.height
            })
            .map_or(0, |i| i.id);
        Ok(self.tree.node(id).into())
    }
    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        let id = self
            .state()?
            .items
            .iter()
            .find(|v| v.focused)
            .map_or(0, |v| v.id);
        Ok(self.tree.node(id).into())
    }
}
impl IInvokeProvider_Impl for Provider_Impl {
    fn Invoke(&self) -> Result<()> {
        self.post(INVOKE, 0)
    }
}
impl IRangeValueProvider_Impl for Provider_Impl {
    fn SetValue(&self, v: f64) -> Result<()> {
        if !(0.0..=100.).contains(&v) || !self.item()?.action.slider() {
            return Err(Error::from_hresult(E_INVALIDARG));
        }
        self.post(RANGE, (v * 100.).round() as isize)
    }
    fn Value(&self) -> Result<f64> {
        Ok(self.item()?.value)
    }
    fn Minimum(&self) -> Result<f64> {
        Ok(0.)
    }
    fn Maximum(&self) -> Result<f64> {
        Ok(100.)
    }
    fn IsReadOnly(&self) -> Result<BOOL> {
        Ok(false.into())
    }
    fn LargeChange(&self) -> Result<f64> {
        Ok(10.)
    }
    fn SmallChange(&self) -> Result<f64> {
        Ok(1.)
    }
}
