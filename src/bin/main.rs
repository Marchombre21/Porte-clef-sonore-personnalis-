#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use portable_atomic::AtomicUsize;

use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::dma::DmaTxStreamBuf;
use esp_hal::gpio::{Event, Input, InputConfig, Level, Output, OutputConfig, Pull, WakeupConfig};
use esp_hal::i2s::master::{Channels, DataFormat, I2s, TdmConfig};
use esp_hal::ram;
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};
use esp_hal::time::Rate;
use esp_hal::{dma_tx_stream_buffer, main};
use log::{error, info};

#[ram(unstable(rtc_fast, persistent))]
static ACTUAL: AtomicUsize = AtomicUsize::new(0);

const DEEP_SLEEP: bool = false;

static SOUNDS: [&[u8]; 4] = [
    include_bytes!("../../assets/phrase1.raw"),
    include_bytes!("../../assets/phrase2.raw"),
    include_bytes!("../../assets/phrase3.raw"),
    include_bytes!("../../assets/phrase4.raw"),
    // include_bytes!("../../assets/phrase5.raw"),
];

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("{}", panic_info);
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32c3 -o unstable-hal -o log

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut button = Input::new(
        peripherals.GPIO3,
        InputConfig::default().with_pull(Pull::Up),
    );

    let wakeup_config = WakeupConfig::default().with_low_power_path(true);
    button.listen(Event::LowLevel);
    button.apply_wakeup_config(&wakeup_config).unwrap();

    let mut tx_buffer = dma_tx_stream_buffer!(4 * 4096, 1024);

    let mut sd_pin = Output::new(peripherals.GPIO4, Level::Low, OutputConfig::default());

    let i2s = I2s::new(
        peripherals.I2S0,
        peripherals.DMA_CH0,
        TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(16000))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::MONO),
    )
    .unwrap();

    let mut i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO6)
        .with_ws(peripherals.GPIO7)
        .with_dout(peripherals.GPIO10)
        .build();

    let delay = Delay::new();
    let mut low_power_handler = LowPower::new(peripherals.LPWR);
    let rtc_config = RtcSleepConfig::default();
    let order = core::sync::atomic::Ordering::Relaxed;

    loop {
        if button.is_low() || button.caused_wakeup() {
            delay.delay_millis(50);
            if button.is_high() && !button.caused_wakeup() {
                continue;
            }
            sd_pin.set_high();

            let (descr, mut buffer) = tx_buffer.split();
            buffer.fill(0);
            let mut written = 0;
            let mut index = ACTUAL.load(order);
            if index >= SOUNDS.len() {
                ACTUAL.store(0, order);
                index = 0;
            }
            let sentence = SOUNDS[index];
            let real_buffer = DmaTxStreamBuf::new(descr, buffer).unwrap();
            let mut transfer = i2s_tx.write(real_buffer).unwrap();
            while written < sentence.len() {
                if transfer.available_bytes() > 0 {
                    let out_written = transfer.push(&sentence[written..]);
                    written += out_written;
                }
            }
            if index >= SOUNDS.len() - 1 {
                ACTUAL.store(0, order);
            } else {
                ACTUAL.store(index + 1, order);
            }

            // Wait for DMA to completely transfer the bytes written above
            let (result, new_i2s_tx, new_tx_buffer) = transfer.wait();
			i2s_tx = new_i2s_tx;
			tx_buffer = new_tx_buffer;

            sd_pin.set_low();

            info!("{:?}", result);
            info!("{:?}", ACTUAL.load(order));
            while button.is_low() {
                delay.delay_millis(100);
            }
            delay.delay_millis(100);
        }
		if DEEP_SLEEP {
			low_power_handler.sleep_deep(rtc_config);
		}
    }
}
