#![no_std]   // Sorgt dafür, dass statt dem Standard (std) nur der Kern (core) eingebunden wird.
#![no_main]  // Verhindert den Standardeinstieg über main() mit Aufrufparametern.
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: embassy_rp::block::ImageDef = embassy_rp::block::ImageDef::secure_exe();

use defmt::*;       // für Ausgabe von Text über die Debug Probe
use defmt_rtt as _; // für Ausgabe von Text über die Debug Probe
use panic_probe as _;   // Zum Bearbeiten von Programmabstürzen

use embassy_executor::Spawner;  // Zum Starten des Programms. Verteilt Zeitslots an mehrere Prozesse.
use embassy_rp::gpio::{Level, Output, Input, Pull}; // Zum Verwenden von Pins als Ein- und Ausgänge
use embassy_time::Timer;    // Timer mit await

use embassy_sync::channel::{Channel, Sender};   // Kanal allgemein und Schreibkanal
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;  // behandelt intern die Nachrichten im Kanal

use embassy_rp::{i2c, bind_interrupts};
use embassy_rp::peripherals::I2C0;

use embassy_sync::mutex::Mutex;
use static_cell::StaticCell;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
});

type I2cBus = Mutex<NoopRawMutex, i2c::I2c<'static, I2C0, i2c::Async>>;
static I2C_BUS: StaticCell<I2cBus> = StaticCell::new();
// Erstellung eines Kanal für eine Taste
// Der Typ 'ThreadModeRawMutex' vermeidet Probleme beim parallelen Zugriff auf einen Kanal
// Mit () wird eine leere Nachricht definiert. Andernfalls könnten Daten übertragen werden.
// Die 3 steht für Puffer von drei Nachrichten.
//   D.h. der Sender kann bis zu drei Nachrichten senden, ohne das der Empfänger die Nachricht liest.
static BUTTON_CHANNEL: Channel<ThreadModeRawMutex, (), 3> = Channel::new();

// Hier wird das Hauptprogramm als eine Task gestartet.
#[embassy_executor::main(executor = "embassy_rp::executor::Executor", entry = "cortex_m_rt::entry")]
async fn main(spawner: Spawner) {  // Mit dem Spawner kann main() weitere Prozesse starten.
    

    // Peripherie des Picos holen
    let p = embassy_rp::init(Default::default());

    let i2c_bus_direct = i2c::I2c::new_async(p.I2C0, p.PIN_5, p.PIN_4, Irqs, i2c::Config::default());
    let i2c_bus = I2C_BUS.init(Mutex::new(i2c_bus_direct));

    

    /*
    {
        let mut i2c_unlocked = i2c_bus.lock().await;
        match i2c_unlocked.write_read_async(0x76_u8, [0xd0], &mut data).await {
            Ok(_) => info!("ID des Wettersensors: {:x}", data[0]),
            Err(_) => info!("Wettersensor nicht gefunden :(")
        }
    }
    */

    let mut bme = sensor::Bme280::new(i2c_bus, 0x76_u8).await;
    bme.init().await;
    
}