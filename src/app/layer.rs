use eframe::egui;

use crate::volume::{Volume, histogram::Histogram};

pub(super) struct Layer {
    volume: Volume,
    texture: Option<egui::TextureHandle>,
    histograms: [Histogram; 3],
    /// luma greyscale histogram, the input for the threshold methods
    grey: Histogram,
}

impl Layer {
    pub(super) fn new(volume: Volume) -> Self {
        let histograms = volume.histograms();
        let grey = volume.grey_histogram();
        Self { volume, texture: None, histograms, grey }
    }

    pub(super) fn volume(&self) -> &Volume {
        &self.volume
    }

    pub(super) fn texture(&self) -> Option<&egui::TextureHandle> {
        self.texture.as_ref()
    }

    /// the only way to change the image, also resets histograms
    pub(super) fn replace_volume(&mut self, volume: Volume) {
        self.histograms = volume.histograms();
        self.grey = volume.grey_histogram();
        self.volume = volume;
        self.texture = None;
    }

    /// renders and uploads the texture if there isn't one yet
    pub(super) fn ensure_texture(&mut self, ctx: &egui::Context, name: &str) {
        if self.texture.is_none() {
            let pixels = self.volume.render();
            let size = [self.volume.width(), self.volume.height()];
            let image = egui::ColorImage::from_rgb(size, &pixels);
            self.texture = Some(ctx.load_texture(name, image, egui::TextureOptions::NEAREST));
        }
    }

    pub(super) fn histograms(&self) -> &[Histogram; 3] {
        &self.histograms
    }

    pub(super) fn grey_histogram(&self) -> &Histogram {
        &self.grey
    }
}
