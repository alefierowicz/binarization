mod landing;
mod layer;
mod viewer;

use crate::threshold::{self, ThresholdMethod};
use crate::{jpeg, loader::load_file, volume::Volume};
use eframe::egui;
use layer::Layer;
use std::path::Path;
pub struct ViewerApp {
    file: Option<LoadedFile>,
    error: Option<String>,
    view: Option<viewer::View>,
    jpeg_quality: u8,
    /// the image pane shows the original instead of the result
    show_original: bool,
    /// what the histogram pane plots: R/G/B or the luma histogram
    histogram_mode: viewer::HistogramMode,
    /// which of R, G, B are drawn in RGB mode
    channels: [bool; 3],
    /// every thresholding method, each keeping its own parameters
    methods: Vec<Box<dyn ThresholdMethod>>,
    /// index into `methods` of the one picked in the dropdown
    selected: usize,
}

/// an open image: the untouched original and the result that operations are applied to.
struct LoadedFile {
    name: String,
    original: Layer,
    result: Layer,
}

impl LoadedFile {
    /// the only place the second copy of the image is made
    fn new(name: String, volume: Volume) -> Self {
        Self { name, original: Layer::new(volume.clone()), result: Layer::new(volume) }
    }
}

impl Default for ViewerApp {
    fn default() -> Self {
        Self {
            file: None,
            error: None,
            view: None,
            jpeg_quality: 90,
            show_original: false,
            histogram_mode: viewer::HistogramMode::Rgb,
            channels: [true; 3],
            methods: threshold::all(),
            selected: 0,
        }
    }
}

impl ViewerApp {
    fn open_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["ppm", "jpg", "jpeg"])
            .add_filter("All files", &["*"])
            .pick_file()
        else {
            return;
        };

        let Some(name) = path.file_name() else {
            self.error = Some("could not read file name.".into());
            return;
        };
        let name = name.to_string_lossy().into_owned();

        match load_file(&path) {
            Ok(volume) => self.set_file(LoadedFile::new(name, volume)),
            Err(msg) => self.error = Some(msg),
        }
    }

    fn save_dialog(&mut self) {
        let Some(file) = &self.file else { return };
        let name_as_jpeg = Path::new(&file.name).with_extension("jpg");

        match rfd::FileDialog::new()
            .add_filter("JPEG", &["jpg"])
            .set_file_name(name_as_jpeg.to_string_lossy())
            .save_file()
        {
            None => (),
            Some(path) => match jpeg::save(file.result.volume(), &path, self.jpeg_quality) {
                Ok(_) => println!("file saved successfully: {}", &path.display()),
                Err(msg) => self.error = Some(msg),
            },
        };
    }

    fn set_file(&mut self, file: LoadedFile) {
        self.file = Some(file);
        self.error = None;
        self.view = None;
    }

    fn set_result(&mut self, vol: Volume) {
        let Some(file) = &mut self.file else {
            return;
        };

        self.error = None;
        file.result.replace_volume(vol);
    }

    fn reset_result(&mut self) {
        let Some(file) = &self.file else { return };
        let original = file.original.volume().clone();

        self.set_result(original);
    }

    /// T from the selected method, computed on the result's grey histogram.
    /// None while no file is open
    fn current_threshold(&self) -> Option<u16> {
        let file = self.file.as_ref()?;
        Some(self.methods[self.selected].threshold(file.result.grey_histogram()))
    }

    /// runs any operation on the result, so operations stack. `op` gets the current result
    /// and returns the new one, or an error message that is shown in the sidebar
    fn apply_to_result(&mut self, op: impl FnOnce(&Volume) -> Result<Volume, String>) {
        let Some(file) = &self.file else { return };

        match op(file.result.volume()) {
            Ok(volume) => self.set_result(volume),
            Err(msg) => self.error = Some(msg),
        }
    }
}

impl eframe::App for ViewerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.file.is_none() {
            self.show_landing(ui);
        } else {
            self.show_main(ui);
        }
    }
}
