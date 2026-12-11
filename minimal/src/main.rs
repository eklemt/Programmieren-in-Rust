#![no_std]   // Sorgt dafür, dass statt dem Standard (std) nur der Kern (core) eingebunden wird.
#![no_main]  // Verhindert den Standardeinstieg über main() mit Aufrufparametern.

use defmt::*;       // für Ausgabe von Text über die Debug Probe
use defmt_rtt as _; // für Ausgabe von Text über die Debug Probe
use panic_probe as _;   // Zum Bearbeiten von Programmabstürzen

use embassy_executor::Spawner;  // Zum Starten des Programms. Verteilt Zeitslots an mehrere Prozesse.
use embassy_rp::gpio::{Level, Output, Input, Pull}; // Zum Verwenden von Pins als Ein- und Ausgänge
use embassy_time::Timer;    // Timer mit await

use embassy_sync::channel::{Channel, Sender};   // Kanal allgemein und Schreibkanal
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;  // behandelt intern die Nachrichten im Kanal

// Erstellung eines Kanal für eine Taste
// Der Typ 'ThreadModeRawMutex' vermeidet Probleme beim parallelen Zugriff auf einen Kanal
// Mit () wird eine leere Nachricht definiert. Andernfalls könnten Daten übertragen werden.
// Die 3 steht für Puffer von drei Nachrichten.
//   D.h. der Sender kann bis zu drei Nachrichten senden, ohne das der Empfänger die Nachricht liest.
static BUTTON_CHANNEL: Channel<ThreadModeRawMutex, (), 3> = Channel::new();

// Hier wird das Hauptprogramm als eine Task gestartet.
#[embassy_executor::main(executor = "embassy_rp::executor::Executor", entry = "cortex_m_rt::entry")]
async fn main(spawner: Spawner) {  // Mit dem Spawner kann main() weitere Prozesse starten.

    // Ausgabe einer Überschrift
    info!("+-------------------------+");
    info!("| Verwendung eines Kanals |");
    info!("+-------------------------+");

    // Peripherie des Picos holen
    let p = embassy_rp::init(Default::default());

    // Eine Task für die grüne Taste an GPIO 22 starten
    spawner.spawn(run_button(
        Input::new(p.PIN_22, Pull::Up),
        BUTTON_CHANNEL.sender()).unwrap()
    );

    // grüne LED an GPIO 12 holen
    let mut led = Output::new(p.PIN_12, Level::Low);

    // Schleife über alle Nachrichten über den Channel
    loop {
        BUTTON_CHANNEL.receive().await; // warten, bis Nachricht vorhanden
        led.toggle();   // Status der LED wechseln
    }
}

// Mit dem Marker '#[embassy_executor::task]' wird eine Task angekündigt.
// Sollen für die Funktion mehrere Tasks gestartet werden,
//   muss die maximale Anzahl angegeben werden,
//   z.B.: '#[embassy_executor::task(pool_size=3)]'
#[embassy_executor::task]
// Eine Funktion für eine Task muss mit 'async' definiert werden.
// Hier erhält die Funktion eine Taste zum Lesen und einen Kanal zum Schreiben.
async fn run_button(
    mut button: Input<'static>, // input button
    channel: Sender<'static, ThreadModeRawMutex, (), 3> // write messages
) {
    // Start einer endlosen Schleife
    loop {
        // Da die Taste nullaktiv ist, wird hier auf den Zustand low gewartet
        button.wait_for_low().await;
        // Zum Entprellen wird 1 ms gewartet
        Timer::after_millis(1).await;
        // Senden einer Nachricht ohne Inhalt
        channel.send(()).await;
        // Warten bis die Taste losgelassen wurde
        button.wait_for_high().await;
        // Nochmaliges Entprellen mit 1 ms
        Timer::after_millis(1).await;
    }
}
