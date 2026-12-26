use alloc::vec::Vec;

use uefi::{
    Result,
    Status,

    proto::console::gop::{
        BltPixel,
        GraphicsOutput,
        PixelFormat,
    },
};

use super::{
    Color,
    gop::Direct,
};

pub(super) trait Blit {
    fn __sios_blt(
        &mut self,
        pixels: &mut [BltPixel],
        width: usize,
        height: usize,
    ) -> Result;
}

enum Surface<'a> {
    Direct(Direct<'a>),

    Buffered {
        output: &'a mut dyn Blit,

        pixels: Vec<BltPixel>,
    },
}

pub struct FrameBuffer<'a> {
    surface: Surface<'a>,

    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> FrameBuffer<'a> {
    pub fn new(
        gop: &'a mut GraphicsOutput,
    ) -> Result<Self> {
        let info = gop.current_mode_info();

        if matches!(
            info.pixel_format(),
            PixelFormat::BltOnly | PixelFormat::Bitmask
        ) {
            return Self::buffered(
                gop,
                info.resolution(),
            );
        }

        let direct = Direct::__sios_gop_open(gop)?;

        Ok(Self {
            width: direct.width(),
            height: direct.height(),
            stride: direct.stride(),

            surface: Surface::Direct(direct),
        })
    }

    pub(crate) fn __sios_uga_open(
        output: &'a mut super::uga::UgaDraw,
    ) -> Result<Self> {
        let dimensions = output.__sios_uga_mode()?;

        Self::buffered(output, dimensions)
    }

    fn buffered(
        output: &'a mut dyn Blit,
        (width, height): (usize, usize),
    ) -> Result<Self> {
        let count = width
            .checked_mul(height)
            .filter(|&count| {
                count > 0 && count <= 8192 * 4320
            })
            .ok_or(Status::BAD_BUFFER_SIZE)?;

        let mut pixels = Vec::new();

        pixels
            .try_reserve_exact(count)
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        pixels.resize(
            count,
            BltPixel::new(0, 0, 0),
        );

        Ok(Self {
            width,
            height,

            stride: width,

            surface: Surface::Buffered {
                output,
                pixels,
            },
        })
    }

    pub fn present(&mut self) -> Result {
        match &mut self.surface {
            Surface::Direct(_) => Ok(()),

            Surface::Buffered {
                output,
                pixels,
            } => {
                output.__sios_blt(
                    pixels,
                    self.width,
                    self.height,
                )
            }
        }
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub const fn stride(&self) -> usize {
        self.stride
    }

    pub fn put_pixel(
        &mut self,
        x: usize,
        y: usize,
        color: Color,
    ) -> bool {
        match &mut self.surface {
            Surface::Direct(framebuffer) => {
                framebuffer.put_pixel(x, y, color)
            }

            Surface::Buffered {
                pixels,
                ..
            } => {
                if x >= self.width || y >= self.height {
                    return false;
                }

                pixels[y * self.width + x] =
                    BltPixel::new(
                        color.r,
                        color.g,
                        color.b,
                    );

                true
            }
        }
    }

    pub fn get_pixel(
        &self,
        x: usize,
        y: usize,
    ) -> Option<Color> {
        match &self.surface {
            Surface::Direct(framebuffer) => {
                framebuffer.get_pixel(x, y)
            }

            Surface::Buffered {
                pixels,
                ..
            } => {
                if x >= self.width || y >= self.height {
                    return None;
                }

                let pixel = pixels[y * self.width + x];

                Some(Color::rgb(
                    pixel.red,
                    pixel.green,
                    pixel.blue,
                ))
            }
        }
    }

    pub fn clear(&mut self, color: Color) {
        self.fill_rect(
            0,
            0,
            self.width,
            self.height,
            color,
        );
    }

    pub fn fill_rect(
        &mut self,
        x: usize,
        y: usize,

        width: usize,
        height: usize,

        color: Color,
    ) {
        match &mut self.surface {
            Surface::Direct(framebuffer) => {
                framebuffer.fill_rect(
                    x,
                    y,
                    width,
                    height,
                    color,
                );
            }

            Surface::Buffered {
                pixels,
                ..
            } => {
                if x >= self.width || y >= self.height {
                    return;
                }

                let right = x
                    .saturating_add(width)
                    .min(self.width);

                let bottom = y
                    .saturating_add(height)
                    .min(self.height);

                for row in y..bottom {
                    let start = row * self.width;

                    pixels[start + x..start + right].fill(
                        BltPixel::new(
                            color.r,
                            color.g,
                            color.b,
                        ),
                    );
                }
            }
        }
    }
}