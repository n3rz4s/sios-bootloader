use uefi::{
    Event,
    boot::{self, EventType, TimerTrigger, Tpl},
    proto::console::text::{Key, ScanCode},
    system,
};

use crate::{boot::x86_64::serial, input::InputEvent};

use super::error::{RuntimeError, RuntimeResult};

const TICKS_PER_SECOND: u64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BootEvent {
    Input(InputEvent),

    Expired,
}

fn decode(key: Key) -> Option<InputEvent> {
    match key {
        Key::Special(ScanCode::UP) => Some(InputEvent::Up),

        Key::Special(ScanCode::DOWN) => Some(InputEvent::Down),

        Key::Special(ScanCode::ESCAPE) => Some(InputEvent::Cancel),

        Key::Printable(character) if character == '\r' || character == '\n' => {
            Some(InputEvent::Confirm)
        }

        _ => None,
    }
}

fn __sios_uefi_create_timer() -> RuntimeResult<Event> {
    unsafe { boot::create_event(EventType::TIMER, Tpl::APPLICATION, None, None) }
        .map_err(|error| RuntimeError::new("Cannot create UEFI timer", error.status()))
}

fn __sios_uefi_close_timer(timer: Event) -> RuntimeResult<()> {
    boot::close_event(timer)
        .map_err(|error| RuntimeError::new("Cannot close UEFI timer", error.status()))
}

fn __sios_uefi_read_keyboard() -> RuntimeResult<Option<InputEvent>> {
    system::with_stdin(|input| {
        let key = input
            .read_key()
            .map_err(|error| RuntimeError::new("Keyboard read failed", error.status()))?;

        Ok(key.and_then(decode))
    })
}

fn __sios_uefi_wait_index(events: &mut [Event]) -> RuntimeResult<usize> {
    boot::wait_for_event(events)
        .map_err(|error| RuntimeError::new("UEFI WaitForEvent failed", error.status()))
}

pub(super) fn __sios_uefi_wait(
    timeout: u16,
    mut on_tick: impl FnMut(u16) -> RuntimeResult<()>,
) -> RuntimeResult<BootEvent> {
    let keyboard = system::with_stdin(|input| input.wait_for_key_event())
        .ok_or_else(|| RuntimeError::aborted("Keyboard event unavailable"))?;

    if timeout == 0 {
        let mut events = [keyboard];

        loop {
            __sios_uefi_wait_index(&mut events)?;

            if let Some(input) = __sios_uefi_read_keyboard()? {
                return Ok(BootEvent::Input(input));
            }
        }
    }

    let deadline = __sios_uefi_create_timer()?;

    let ticker = match __sios_uefi_create_timer() {
        Ok(timer) => timer,

        Err(error) => {
            __sios_uefi_close_timer(deadline)?;

            return Err(error);
        }
    };

    let mut events = [deadline, keyboard, ticker];

    let result = (|| -> RuntimeResult<BootEvent> {
        let duration = u64::from(timeout) * TICKS_PER_SECOND;

        boot::set_timer(&events[0], TimerTrigger::Relative(duration)).map_err(|error| {
            RuntimeError::new("Cannot configure autoboot deadline", error.status())
        })?;

        boot::set_timer(&events[2], TimerTrigger::Periodic(TICKS_PER_SECOND)).map_err(|error| {
            RuntimeError::new("Cannot configure countdown timer", error.status())
        })?;

        serial::write_line(format_args!("[TIMER] Armed for {} seconds", timeout,));

        let mut remaining = timeout;

        loop {
            match __sios_uefi_wait_index(&mut events)? {
                0 => {
                    serial::write_line(format_args!("[TIMER] Deadline expired",));

                    return Ok(BootEvent::Expired);
                }

                1 => {
                    let Some(input) = __sios_uefi_read_keyboard()? else {
                        continue;
                    };

                    serial::write_line(format_args!("[TIMER] Input received: {:?}", input,));

                    return Ok(BootEvent::Input(input));
                }

                2 => {
                    if remaining > 1 {
                        remaining -= 1;

                        on_tick(remaining)?;

                        #[cfg(debug_assertions)]
                        serial::write_line(format_args!("[TIMER] Remaining: {}", remaining,));
                    }
                }

                _ => {
                    return Err(RuntimeError::aborted("Invalid UEFI event index"));
                }
            }
        }
    })();

    let [deadline, _, ticker] = events;

    let deadline_result = __sios_uefi_close_timer(deadline);

    let ticker_result = __sios_uefi_close_timer(ticker);

    deadline_result?;
    ticker_result?;

    result
}
