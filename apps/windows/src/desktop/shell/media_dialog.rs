//! Keep Explorer's ordinary file opening and folder navigation. A second
//! acceptance action picks the highlighted directory or the one being viewed.
use std::cell::Cell;
use windows::{
    Win32::{
        Foundation::{HWND, S_OK},
        System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER},
        UI::Shell::*,
    },
    core::*,
};

const FOLDER: u32 = 1;

pub(super) fn show(dialog: &IFileDialog, owner: HWND) -> Result<IShellItem> {
    let events = ComObject::new(FolderChoice(Cell::new(None)));
    let controls: IFileDialogCustomize = dialog.cast()?;
    // SAFETY: the modal dialog and its sink live on the owner STA. Unadvise
    // on both success and cancellation. The sink never retains the dialog.
    unsafe {
        dialog.SetTitle(w!("Open a file or folder"))?;
        controls.AddPushButton(FOLDER, w!("Open current folder"))?;
        controls.MakeProminent(FOLDER)?;
        let cookie = dialog.Advise(&events.to_interface::<IFileDialogEvents>())?;
        let result = dialog.Show(Some(owner));
        dialog.Unadvise(cookie)?;
        result?;
        // Closing from OnButtonClicked does not populate GetResult.
        events.get().0.take().map_or_else(|| dialog.GetResult(), Ok)
    }
}

#[implement(IFileDialogEvents, IFileDialogControlEvents)]
struct FolderChoice(Cell<Option<IShellItem>>);

fn selected_folder(dialog: &IFileDialog) -> Option<IShellItem> {
    let required = SFGAO_FOLDER | SFGAO_FILESYSTEM;
    // SAFETY: the callback supplies a live dialog. Only retain an owned item.
    unsafe {
        let item = dialog.GetCurrentSelection().ok()?;
        item.GetAttributes(required)
            .ok()?
            .contains(required)
            .then_some(item)
    }
}

impl IFileDialogControlEvents_Impl for FolderChoice_Impl {
    fn OnButtonClicked(&self, controls: Ref<IFileDialogCustomize>, id: u32) -> Result<()> {
        if id == FOLDER {
            let dialog: IFileDialog = controls.ok()?.cast()?;
            // SAFETY: the shell calls this synchronously inside Show. Copy the
            // result before Close returns control to the owner.
            unsafe {
                let folder = selected_folder(&dialog).map_or_else(|| dialog.GetFolder(), Ok)?;
                self.0.set(Some(folder));
                if let Err(e) = dialog.Close(S_OK) {
                    self.0.take();
                    return Err(e);
                }
            }
        }
        Ok(())
    }
    fn OnItemSelected(&self, _: Ref<IFileDialogCustomize>, _: u32, _: u32) -> Result<()> {
        Ok(())
    }
    fn OnCheckButtonToggled(&self, _: Ref<IFileDialogCustomize>, _: u32, _: BOOL) -> Result<()> {
        Ok(())
    }
    fn OnControlActivating(&self, _: Ref<IFileDialogCustomize>, _: u32) -> Result<()> {
        Ok(())
    }
}

impl IFileDialogEvents_Impl for FolderChoice_Impl {
    fn OnSelectionChange(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        let dialog = dialog.ok()?;
        let controls: IFileDialogCustomize = dialog.cast()?;
        let label = if selected_folder(dialog).is_some() {
            w!("Open selected folder")
        } else {
            w!("Open current folder")
        };
        // SAFETY: the control belongs to this dialog and the label is static.
        unsafe { controls.SetControlLabel(FOLDER, label) }
    }
    fn OnFolderChange(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        self.OnSelectionChange(dialog)
    }
    fn OnFolderChanging(&self, _: Ref<IFileDialog>, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn OnFileOk(&self, _: Ref<IFileDialog>) -> Result<()> {
        Ok(())
    }
    fn OnTypeChange(&self, _: Ref<IFileDialog>) -> Result<()> {
        Ok(())
    }
    fn OnShareViolation(
        &self,
        _: Ref<IFileDialog>,
        _: Ref<IShellItem>,
    ) -> Result<FDE_SHAREVIOLATION_RESPONSE> {
        Ok(FDESVR_DEFAULT)
    }
    fn OnOverwrite(
        &self,
        _: Ref<IFileDialog>,
        _: Ref<IShellItem>,
    ) -> Result<FDE_OVERWRITE_RESPONSE> {
        Ok(FDEOR_DEFAULT)
    }
}
