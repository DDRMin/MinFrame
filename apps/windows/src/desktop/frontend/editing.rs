use super::*;

impl Frontend {
    pub(super) fn edit(&mut self, edit: Edit, w: &Window, p: &mut Player) -> Result<Request> {
        let u = &mut self.ui;
        let mut next = pop_menu(u);
        let anchor = u.popup.as_ref().map_or(Rect::default(), |v| v.anchor);
        let mut keys = u.bindings.clone();
        let mut save = true;
        match edit {
            Edit::Field if u.editor.text.is_empty() => {
                u.focus = Some(Action::Edit(edit));
                return Ok(Request::None);
            }
            Edit::Field | Edit::Apply => match next {
                Menu::Step(i) => {
                    keys.step(
                        i,
                        u.editor.text.parse().map_err(|_| "Enter a whole number")?,
                    )?;
                    next = Menu::Steps
                }
                Menu::GoTo => {
                    let t = timestamp(&u.editor.text)?;
                    if u.details.duration > 0. && t > u.details.duration {
                        return Err("Time is beyond the end".into());
                    }
                    p.seek_to(t)?;
                    u.dismiss();
                    return Ok(Request::None);
                }
                Menu::Name => {
                    keys.save_as(u.editor.text.trim())?;
                    next = Menu::Profiles
                }
                _ => return Ok(Request::None),
            },
            Edit::Search => {
                u.editor.search.clear();
                save = false
            }
            Edit::Category(c) => {
                u.editor.category = c;
                next = INPUT;
                save = false
            }
            Edit::Capture => {
                u.editor.captured = None;
                u.focus = Some(Action::Edit(edit));
                return Ok(Request::None);
            }
            Edit::Bar => {
                u.editor.bar = !u.editor.bar;
                u.editor.captured = None;
                u.focus = Some(Action::Edit(Edit::Capture));
                if let Some(p) = &mut u.popup {
                    p.scroll = 0
                }
                return Ok(Request::None);
            }
            Edit::Save(_) | Edit::Reset | Edit::Remove => {
                let Some((i, k)) = u.assignment() else {
                    return Ok(Request::None);
                };
                let d = &ACTIONS[i];
                next = Menu::Bindings(i);
                if edit == Edit::Reset {
                    keys.reset(|other| d.id == other.id)?
                } else if let Edit::Save(mode) = edit {
                    let Some(c) = u.editor.captured else {
                        return Ok(Request::None);
                    };
                    if mode == Resolution::Check
                        && keys.owner(c).is_some_and(|owner| owner.id != d.id)
                    {
                        next = Menu::Conflict(i, k);
                        save = false
                    } else {
                        keys.change(d, k, Some(c), mode)?
                    }
                } else {
                    keys.change(d, k, None, Resolution::Check)?
                }
            }
            Edit::ResetCategory => {
                if let Some(i) = u.editor.category {
                    keys.reset(|d| d.category == CATEGORIES[i])?
                }
            }
            Edit::Restore => {
                keys.restore()?;
                next = INPUT
            }
            Edit::Repeat => keys.toggle_repeat()?,
            Edit::Preset(i) => {
                let name = keys.names().nth(i).ok_or("Unknown preset")?.to_owned();
                keys.select(&name)?;
            }
            Edit::Import | Edit::Export => {
                save = shell::transfer_keys(w.hwnd, &mut keys, edit == Edit::Import)?
            }
        }
        if save {
            shell::save_keys(&keys)?;
            u.bindings = keys;
        }
        u.open(next, anchor, true);
        Ok(Request::None)
    }
}
