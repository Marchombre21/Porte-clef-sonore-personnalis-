#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::ops::{Deref, DerefMut};

use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::dma::DmaTxStreamBuf;
use esp_hal::i2s::master::{Channels, DataFormat, I2s, TdmConfig};
use esp_hal::time::Rate;
use esp_hal::{dma_tx_stream_buffer, main};
use log::{error, info};

// static PHRASES: [&[u8]; 5] = [
//     include_bytes!("../../assets/phrase1.raw"),
//     include_bytes!("../../assets/phrase2.raw"),
//     include_bytes!("../../assets/phrase3.raw"),
//     include_bytes!("../../assets/phrase4.raw"),
//     include_bytes!("../../assets/phrase5.raw"),
//     ];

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

    // let button = Input::new(
    //     peripherals.GPIO3,
    //     InputConfig::default().with_pull(Pull::Up),
    // );

    let mut tx_buffer = dma_tx_stream_buffer!(4 * 4092, 1024);
    let samples: &[u8] = &[0; 32000]; // Make sure you're handling a slice with actual data
	
	let mut sd_pin = Output::new(peripherals.GPIO4, Level::Low, OutputConfig::default());
	
    let i2s = I2s::new(
		peripherals.I2S0,
        peripherals.DMA_CH0,
        TdmConfig::new_tdm_philips()
		.with_sample_rate(Rate::from_hz(16000))
		.with_data_format(DataFormat::Data16Channel16)
		.with_channels(Channels::MONO),
    ).unwrap();
	
    let mut i2s_tx = i2s
	.i2s_tx
	.with_bclk(peripherals.GPIO6)
	.with_ws(peripherals.GPIO7)
	.with_dout(peripherals.GPIO10)
	.build();


	loop {
		sd_pin.set_high();
	
		let (descr, mut buffer) = tx_buffer.split();
		buffer.fill(0);
		let real_buffer = DmaTxStreamBuf::new(descr, buffer).unwrap();
		let mut transfer = i2s_tx.write(real_buffer).unwrap();
		let mut written = 0;
		let samples_len = samples.len();
		while written < samples_len {
			if transfer.available_bytes() > 0 {
				let out_written = transfer.push(&samples[written..]);
				written += out_written;
			}
		}
	
		// Wait for DMA to completely transfer the bytes written above
		let (result, i2s_tx_new, tx_buffer_new) = transfer.wait();
		i2s_tx = i2s_tx_new;
		tx_buffer = tx_buffer_new;
		sd_pin.set_low();
	
		info!("{:?}", result);
		
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.2.2/examples
}
