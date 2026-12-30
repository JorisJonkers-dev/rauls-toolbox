// SPDX-License-Identifier: GPL-3.0-only

//! The shapes and the colours of faces. `nvdata-face` reads them.

use std::sync::Arc;

use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;

use super::{ConvertCtx, Converter};
use crate::face::{FaceColours, FaceShapes};

/// Reads `.egm` files.
#[derive(Debug, Clone, Copy)]
pub struct ShapesConverter;

impl Converter for ShapesConverter {
    const EXTENSION: &'static str = "egm";
    type Out = FaceShapes;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<FaceShapes, String> {
        let shapes = Shapes::read(bytes).map_err(|error| error.to_string())?;
        Ok(FaceShapes(Arc::new(shapes)))
    }
}

/// Reads `.egt` files.
#[derive(Debug, Clone, Copy)]
pub struct ColoursConverter;

impl Converter for ColoursConverter {
    const EXTENSION: &'static str = "egt";
    type Out = FaceColours;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<FaceColours, String> {
        let colours = Colours::read(bytes).map_err(|error| error.to_string())?;
        Ok(FaceColours(Arc::new(colours)))
    }
}
