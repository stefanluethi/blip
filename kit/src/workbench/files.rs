//! Opening and saving files: with the dialogs of the system natively, and with a file
//! input and a download on the web.

use std::sync::mpsc::{Receiver, Sender, channel};

/// The kinds of files blip opens and saves.
#[derive(Clone, Copy)]
pub enum Kind {
    Recording,
    Presets,
}

impl Kind {
    /// The name of the file type in the dialogs of the system.
    #[cfg(not(target_arch = "wasm32"))]
    fn name(self) -> &'static str {
        match self {
            Kind::Recording => "blip recording",
            Kind::Presets => "blip presets",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Kind::Recording => "blip",
            Kind::Presets => "json",
        }
    }
}

/// A file the user opened.
pub struct File {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl File {
    /// The file `name` with its `bytes`, or why they could not be read.
    fn read(name: String, bytes: Result<Vec<u8>, String>) -> Result<File, String> {
        match bytes {
            Ok(bytes) => Ok(File { name, bytes }),
            Err(error) => Err(format!("{name} cannot be read: {error}")),
        }
    }
}

/// The files the user opens, which arrive later on the web.
pub struct Files {
    sender: Sender<Result<File, String>>,
    receiver: Receiver<Result<File, String>>,
}

impl Default for Files {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self { sender, receiver }
    }
}

impl Files {
    /// A file opened since the last call, or why it could not be read.
    pub fn try_recv(&self) -> Option<Result<File, String>> {
        self.receiver.try_recv().ok()
    }

    /// Lets the user choose a file of `kind` to open, which [`Self::try_recv`] returns.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(&self, kind: Kind, _ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(kind.name(), &[kind.extension()])
            .pick_file()
        else {
            return;
        };
        let bytes = std::fs::read(&path).map_err(|error| error.to_string());
        self.sender
            .send(File::read(path.display().to_string(), bytes))
            .ok();
    }

    /// Lets the user choose a file of `kind` to open, which [`Self::try_recv`] returns.
    #[cfg(target_arch = "wasm32")]
    pub fn open(&self, kind: Kind, ctx: &egui::Context) {
        if let Err(error) = web::open(kind, self.sender.clone(), ctx.clone()) {
            let error = format!("A file cannot be opened: {error:?}");
            self.sender.send(Err(error)).ok();
        }
    }

    /// Opens the files dropped on the window.
    pub fn receive_dropped(&self, ctx: &egui::Context) {
        for dropped in ctx.input(|input| input.raw.dropped_files.clone()) {
            let name = dropped.path().display().to_string();
            let read = move |bytes| File::read(name.clone(), bytes);
            #[cfg(not(target_arch = "wasm32"))]
            self.sender.send(read(dropped.bytes())).ok();
            #[cfg(target_arch = "wasm32")]
            {
                let (sender, ctx) = (self.sender.clone(), ctx.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    sender.send(read(dropped.bytes_async().await)).ok();
                    ctx.request_repaint();
                });
            }
        }
    }
}

/// The label of a button or menu item `text` that saves with [`save`]: natively with
/// an ellipsis, as a dialog asks where to save, on the web without, as it downloads at
/// once.
pub fn save_label(text: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        text.to_owned()
    } else {
        format!("{text}…")
    }
}

/// Lets the user save `bytes` as a file of `kind` named `name` by default. Returns the
/// name of the file it was saved as, to tell the user, or `None` if the user
/// cancelled.
#[cfg(not(target_arch = "wasm32"))]
pub fn save(kind: Kind, name: &str, bytes: &[u8]) -> Result<Option<String>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(kind.name(), &[kind.extension()])
        .set_file_name(name)
        .save_file()
    else {
        return Ok(None);
    };
    write(&path, bytes)
        .map_err(|error| format!("{} cannot be written: {error}", path.display()))?;
    let saved = path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    Ok(Some(saved))
}

/// Writes `bytes` to the file at `path`. A file there is replaced once all is written
/// beside it, so that it stays as it was if that fails, e.g. on a full disk.
#[cfg(not(target_arch = "wasm32"))]
fn write(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::{fs, io::Write as _};
    // the file a symlink points to, so that the symlink stays one
    let Ok(target) = path.canonicalize() else {
        return fs::write(path, bytes);
    };
    // a file that may not be written is not replaced either
    let old = fs::OpenOptions::new().write(true).open(&target);
    let permissions = old?.metadata()?.permissions();
    let beside = target.with_added_extension("saving");
    if let Ok(mut new) = fs::File::create(&beside) {
        new.set_permissions(permissions).ok();
        // a network drive may tell only when synced that it is full
        let written = new.write_all(bytes).and_then(|()| new.sync_all());
        if written.is_ok() && fs::rename(&beside, &target).is_ok() {
            return Ok(());
        }
        fs::remove_file(&beside).ok();
        written?;
    }
    // the folder takes no new file, or not in place of this one
    fs::write(target, bytes)
}

/// Lets the user save `bytes` as a file of `kind` named `name` by default. Returns the
/// name of the file it was saved as, to tell the user, as far as the browser tells:
/// once it is downloaded.
#[cfg(target_arch = "wasm32")]
pub fn save(_kind: Kind, name: &str, bytes: &[u8]) -> Result<Option<String>, String> {
    web::download(name, bytes)
        .map(|()| Some(name.to_owned()))
        .map_err(|error| format!("The download failed: {error:?}"))
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{File, Kind};
    use std::sync::mpsc::Sender;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    fn document() -> Result<web_sys::Document, JsValue> {
        web_sys::window()
            .and_then(|window| window.document())
            .ok_or_else(|| JsValue::from_str("no document"))
    }

    /// Clicks a file input, sends the chosen file to `sender`.
    pub fn open(
        kind: Kind,
        sender: Sender<Result<File, String>>,
        ctx: egui::Context,
    ) -> Result<(), JsValue> {
        let input: web_sys::HtmlInputElement = document()?.create_element("input")?.dyn_into()?;
        input.set_type("file");
        input.set_accept(&format!(".{}", kind.extension()));
        let chosen = input.clone();
        let on_change = Closure::once_into_js(move || {
            let Some(file) = chosen.files().and_then(|files| files.get(0)) else {
                return;
            };
            wasm_bindgen_futures::spawn_local(async move {
                let name = file.name();
                let read = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await;
                let bytes = read
                    .map(|buffer| js_sys::Uint8Array::new(&buffer).to_vec())
                    .map_err(|error| format!("{error:?}"));
                sender.send(File::read(name, bytes)).ok();
                ctx.request_repaint();
            });
        });
        input.set_onchange(Some(on_change.unchecked_ref()));
        input.click();
        Ok(())
    }

    /// Downloads `bytes` as a file named `name`.
    pub fn download(name: &str, bytes: &[u8]) -> Result<(), JsValue> {
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("application/octet-stream");
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let link: web_sys::HtmlAnchorElement = document()?.create_element("a")?.dyn_into()?;
        link.set_href(&url);
        link.set_download(name);
        link.click();
        // the download may still read the blob, so it is released a bit later
        let revoke = Closure::once_into_js(move || {
            web_sys::Url::revoke_object_url(&url).ok();
        });
        web_sys::window()
            .ok_or_else(|| JsValue::from_str("no window"))?
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                revoke.unchecked_ref(),
                10_000,
            )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
