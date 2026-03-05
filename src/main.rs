#![no_std]
#![no_main]

use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // d13 не підтримує PWM на Mega — використай d2, d3, d4 тощо
    let _pwm_pin = pins.d11.into_output();
    let tc3 = dp.TC1;

    // Налаштування Timer3 для PWM
    tc3.tccr1a()
        .write(|w| unsafe { w.wgm1().bits(0b01).com1a().bits(0b10) });
    tc3.tccr1b()
        .write(|w| unsafe { w.wgm1().bits(0b01).cs1().prescale_64() });

    let mut brightness: u8 = 0;
    let mut fade_amount: i8 = 5;

    loop {
        // Встановити яскравість через OCR1A
        tc3.ocr1a().write(|w| unsafe { w.bits(brightness as u16) });

        brightness = brightness.wrapping_add(fade_amount as u8);

        if brightness == 0 || brightness == 255 {
            fade_amount = -fade_amount;
        }

        arduino_hal::delay_ms(10);
    }
}
