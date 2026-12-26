use uefi::{
    Handle,
    Result,

    boot::{
        self,
        OpenProtocolAttributes,
        OpenProtocolParams,
        ScopedProtocol,
    },

    proto::{
        ProtocolPointer,
        console::gop::GraphicsOutput,
    },
};

use crate::{
    boot::x86_64::serial,

    graphics::{
        FrameBuffer,
        uga::UgaDraw,
    },
};

pub fn open_graphics_output()
    -> Result<ScopedProtocol<GraphicsOutput>>
{
    let handle =
        boot::get_handle_for_protocol::<GraphicsOutput>()?;

    __sios_open_display(handle)
}

fn __sios_open_display<P: ProtocolPointer>(
    handle: Handle,
) -> Result<ScopedProtocol<P>> {
    let params = OpenProtocolParams {
        handle,

        agent: boot::image_handle(),

        controller: None,
    };

    unsafe {
        boot::open_protocol::<P>(
            params,
            OpenProtocolAttributes::GetProtocol,
        )
    }
}

pub(crate) fn with_graphics<T>(
    mut attempt: impl FnMut(
        &mut FrameBuffer<'_>,
    ) -> Option<T>,
) -> Option<T> {
    for handle in boot::find_handles::<GraphicsOutput>()
        .unwrap_or_default()
    {
        let Ok(mut output) =
            __sios_open_display::<GraphicsOutput>(handle)
        else {
            continue;
        };

        let Ok(mut framebuffer) =
            FrameBuffer::new(&mut output)
        else {
            continue;
        };

        serial::write_line(format_args!(
            "[VIDEO] GOP {}x{}",
            framebuffer.width(),
            framebuffer.height(),
        ));

        if let Some(result) = attempt(&mut framebuffer) {
            return Some(result);
        }
    }

    for handle in boot::find_handles::<UgaDraw>()
        .unwrap_or_default()
    {
        let Ok(mut output) =
            __sios_open_display::<UgaDraw>(handle)
        else {
            continue;
        };

        let Ok(mut framebuffer) =
            FrameBuffer::__sios_uga_open(&mut output)
        else {
            continue;
        };

        serial::write_line(format_args!(
            "[VIDEO] UGA {}x{}",
            framebuffer.width(),
            framebuffer.height(),
        ));

        if let Some(result) = attempt(&mut framebuffer) {
            return Some(result);
        }
    }

    None
}