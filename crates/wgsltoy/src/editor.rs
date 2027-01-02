use crate::prelude::*;
use eframe::egui::{self, Button, Context, ScrollArea, Window};
use egui_file_dialog::{DialogMode, FileDialog};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// A file handle consisting of a [`std::fs::File`] and an associated
/// [`std::path::PathBuf`].
#[derive(Debug)]
struct NamedFile {
    path: PathBuf,
    file: File,
}

#[allow(dead_code)]
impl NamedFile {
    /// Returns new [`NamedFile`] from `path`, creating `path` if it doesn't
    /// exist.
    fn new(path: &Path) -> std::io::Result<Self> {
        // let file = File::create_new(&path).or_else(|e| {
        //     if e.kind() == std::io::ErrorKind::AlreadyExists {
        //         File::open(&path)
        //     } else {
        //         Err(e)
        //     }
        // })?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;
        Ok(Self {
            path: path.to_owned(),
            file,
        })
    }

    /// Will check to make sure that the file still exists.
    fn ensure(&mut self) -> std::io::Result<()> {
        if !self.path.exists() {
            self.file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(&self.path)?;
        }
        Ok(())
    }

    /// Returns the full path to file.
    /// # Useful Methods
    /// - [`parent(&self) -> Option<&Path>`](std::path::Path::parent())
    /// - [`file_name(&self) -> Option<&OsStr>`](std::path::Path::file_name())
    fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// Wrapper around [`std::path::Path::file_name()`] to safely return file
    /// name as [`String`].
    fn name(&self) -> Option<String> {
        match self.path().file_name() {
            Some(os_str) => os_str.to_str().map(String::from),
            None => None,
        }
    }

    /// Read file into a buffer.
    fn read_mut(&mut self, buffer: &mut String) -> std::io::Result<()> {
        self.ensure()?;
        self.file.read_to_string(buffer).map(|_| ())
    }

    /// Write file.
    fn write(&mut self, contents: &[u8]) -> std::io::Result<()> {
        self.ensure()?;
        self.file.write_all(contents)
    }
}

#[derive(Debug)]
pub struct TextDocument {
    /// Handle on the underlying file.
    /// The `None` variant represents a new document.
    file: Option<NamedFile>,
    /// The entire textual contents of the document to written to file.
    buffer: String,
}

#[allow(dead_code)]
impl TextDocument {
    /// Creates an empty document with no associated file handle.
    fn new() -> Self {
        Self {
            file: None,
            buffer: String::new(),
        }
    }

    /// Creates a new file in `path` if it doesn't exist, and returns the
    /// resultant [`TextDocument`].
    fn from(path: &Path) -> std::io::Result<Self> {
        let mut file = NamedFile::new(path)?;
        // let bytes = file.read()?;
        let mut buffer = String::new();
        file.read_mut(&mut buffer)?;
        Ok(Self {
            file: Some(file),
            buffer,
        })
    }

    /// # Foreword
    /// I'm new to this!!!
    /// ## Description
    /// Simply checks if document has an associated file handle.
    fn is_new(&self) -> bool {
        match self.file {
            Some(_) => false,
            None => true,
        }
    }

    /// Alias to [`self.file.path()`](NamedFile::path()).
    fn path(&self) -> Option<PathBuf> {
        if let Some(file) = &self.file {
            Some(file.path())
        } else {
            None
        }
    }

    /// Alias to [`self.file.name()`](NamedFile::name()).
    fn name(&self) -> Option<String> {
        if let Some(file) = &self.file {
            file.name()
        } else {
            None
        }
    }

    /// Returns the display name of the document.
    /// NOTICE: May contain `U+FFFD REPLACEMENT CHARACTER (�)` for characters
    /// that cannot be displayed.
    fn title(&self) -> String {
        match &self.file {
            Some(f) => match f.path().file_name().clone() {
                Some(name) => name.to_string_lossy().into_owned(),
                _ => String::from("�"),
            },
            None => String::from("New Document"),
        }
    }

    /// Saves document to the associated file if it exists.
    /// If there is no associated file, will return
    /// [`std::io::ErrorKind::NotFound`].
    fn save(&mut self) -> std::io::Result<()> {
        let Self { file, buffer } = self;
        match file {
            Some(file) => Ok({
                debug!("Acquired file descriptor: {:?}", file);
                file.write(buffer.as_bytes())?;
            }),
            None => Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "New document has no associated file.",
            )),
        }
    }

    /// Attaches associated file to document before calling [`Self::save()`].
    fn saveas(&mut self, path: &Path) -> std::io::Result<()> {
        self.file = Some(NamedFile::new(path)?);
        self.save()
    }

    /// Modifies file handle to point to a new file path.
    /// Notice: Does not automatically save document, must call [`Self::save()`]
    /// afterward.
    fn rename(&mut self, _path: &Path) -> std::io::Result<()> {
        todo!()
    }
}

/// Code editor window with syntax highlighting and tabs.
pub struct WgslEditor {
    pub open: bool,
    pub documents: Vec<TextDocument>,
    pub active_document: usize,
    file_dialog: FileDialog,
    pending_file: Option<PathBuf>,
}

trait TextDocumentList {
    /// Safe method to add a document to the editor, returning its index.
    /// Will return an existing index if another document points to the same
    /// file.
    fn push_document(&mut self, document: TextDocument) -> usize;
}

impl TextDocumentList for Vec<TextDocument> {
    fn push_document(&mut self, document: TextDocument) -> usize {
        if let Some(file) = document.file.as_ref() {
            for (i, doc) in self.iter().enumerate() {
                // Check path equality instead of file handle, as the path
                // determines where the handle is "attached".
                if doc.file.as_ref().is_some_and(|df| df.path == file.path) {
                    return i;
                }
            }
        }
        // No existing document found, or this document has no associated file.
        self.push(document);
        self.len() - 1
    }
}

impl WgslEditor {
    pub fn new() -> WgslEditor {
        let mut documents = Vec::new();
        documents.push_document(TextDocument::new());
        Self {
            open: false,
            documents,
            active_document: 0,
            file_dialog: FileDialog::new().default_file_name("untitled.wgsl"),
            pending_file: None,
        }
    }

    pub fn show(&mut self, ctx: &Context) {
        // State:
        let Self {
            documents,
            active_document,
            open,
            file_dialog,
            pending_file,
        } = self;

        // Actions:
        let mut action_save = false;
        let mut action_saveas = false;
        let mut action_open = false;
        let mut action_empty = false;

        Window::new("text_editor")
            .open(open)
            .resizable(true)
            .show(ctx, |ui| {
                // Tab Bar:
                ui.scope(|ui| {
                    ui.horizontal(|ui| {
                        ui.menu_button("☰", |ui| {
                            action_save = ui.button("save").clicked();
                            action_saveas = ui.button("save as").clicked();
                            action_open = ui.button("open").clicked();
                        });
                        let scroll = &mut ui.spacing_mut().scroll;
                        scroll.bar_width = 4.0;
                        scroll.handle_min_length = 32.0;
                        ScrollArea::horizontal()
                            .id_salt("text_editor_tabs")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for (i, d) in documents.iter().enumerate() {
                                        let title = format!("{i}: {}", d.title());
                                        let button = ui.add(if *active_document == i {
                                            // highlight active document
                                            Button::new(&title)
                                                .fill(ui.visuals().widgets.hovered.bg_fill)
                                        } else {
                                            Button::new(&title)
                                        });
                                        if button.clicked() {
                                            debug!("Tab clicked: {:?}", &title);
                                            *active_document = i;
                                        }
                                    }
                                    action_empty = ui.button("+").clicked();
                                });
                            });
                    });
                    ui.separator();
                });

                // Text Buffer:
                ui.scope(|ui| {
                    ScrollArea::vertical()
                        .id_salt("text_editor_buffer")
                        .show(ui, |ui| {
                            let theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(
                                ui.ctx(),
                                ui.style(),
                            );
                            let mut layouter =
                                |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                                    let mut layout_job =
                                        egui_extras::syntax_highlighting::highlight(
                                            ui.ctx(),
                                            ui.style(),
                                            &theme,
                                            buf.as_str(),
                                            "wgsl",
                                        );
                                    layout_job.wrap.max_width = wrap_width;
                                    ui.fonts_mut(|f| f.layout_job(layout_job))
                                };
                            match documents.get_mut(*active_document) {
                                Some(TextDocument { buffer, .. }) => {
                                    ui.add(
                                        egui::TextEdit::multiline(buffer)
                                            .font(egui::TextStyle::Monospace) // set cursor height
                                            .code_editor()
                                            .desired_width(f32::INFINITY)
                                            .desired_rows(60)
                                            .layouter(&mut layouter),
                                    );
                                }
                                None => (),
                            }
                        });
                });

                // Update State:
                if action_save {
                    action_saveas = match documents.get_mut(*active_document) {
                        Some(doc) => {
                            if let Some(_) = &doc.file {
                                doc.save()
                                    .inspect_err(|e| {
                                        warn!(
                                            "Encountered error while saving file {:?}: {:?}",
                                            &doc.file, e
                                        )
                                    })
                                    .is_err()
                            } else {
                                info!("Document has no associated file on disk.");
                                true
                            }
                        }
                        _ => {
                            warn!("Could not find document.");
                            true
                        }
                    };
                }
                if action_saveas {
                    *file_dialog = FileDialog::new().default_file_name("untitled.wgsl");
                    if let Some(doc) = documents.get(*active_document) {
                        if let Some(path) = doc.path() {
                            if let Some(name) = doc.name() {
                                *file_dialog = FileDialog::new()
                                    .initial_directory(path)
                                    .default_file_name(&name.to_string());
                            }
                        }
                    }
                    info!("Opening save dialog.");
                    file_dialog.save_file();
                }
                if action_open {
                    *file_dialog = FileDialog::new();
                    file_dialog.pick_file();
                }
                if action_empty {
                    debug!("Opening empty file.");
                    *active_document = documents.push_document(TextDocument::new());
                }

                // File Dialog:
                file_dialog.update(ui);
                if let Some(path) = file_dialog.take_picked() {
                    if pending_file.is_none() {
                        *pending_file = Some(path.to_path_buf());
                        debug!("Pending file: {:?}", pending_file);
                    }
                }

                // Execute File Actions:
                if let Some(path) = pending_file.take() {
                    match file_dialog.mode() {
                        // action_saveas
                        DialogMode::SaveFile => {
                            debug!("Saving file: {:?}", path);
                            if let Some(doc) = documents.get_mut(*active_document) {
                                if let Err(e) = doc.saveas(path.as_path()) {
                                    dbg!();
                                    warn!(
                                        "Encountered error while saving document {:?}: {:?}",
                                        path, e
                                    );
                                };
                            };
                        }
                        // action_open
                        DialogMode::PickFile => {
                            debug!("Picked file: {:?}", path);
                            let mut open = || -> std::io::Result<()> {
                                let new_doc = TextDocument::from(path.as_path())?;
                                match documents.get_mut(*active_document) {
                                    Some(doc) if doc.is_new() => Ok(*doc = new_doc),
                                    _ => Ok({
                                        *active_document = documents.push_document(new_doc);
                                    }),
                                }
                            };
                            if let Err(e) = open() {
                                warn!(
                                    "Encountered error while opening document {:?}: {:?}",
                                    path, e
                                );
                            };
                        }
                        _ => (),
                    }
                }
            });
    }
}
