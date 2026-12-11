mod sensor {
    struct Bme280 {
        i2c: &'static super::I2cBus,
        adress: [u8]
    }

    impl Bme280 {
        fn new(bus: Mutex, adress: &[u8]) -> Bme280 {
            //anlegen der struktur
            Bme280 {
                bus,
                adress
            }
        }

        fn init(&mut self) {
            // id des sensors prüfen
            let i2c_bus = self.i2c;
            let bus_adress = self.adress;
            let mut data =[0_u8];

            let mut i2c_unlocked = i2c_bus.lock().await;
            match i2c_unlocked.write_read_async(bus_adress, [0xd0], &mut data).await {
                Ok(_) => info!("ID des Wettersensors: {:x}", data[0]),
                //mit panic beenden bei fehler
                Err(_) => panic!("Wettersensor nicht gefunden :(")
            }
        }

        fn read_u8(s: &mut self, register: &[u8]) {
        // erwartet self und Registeradresse

        // liest byte von wettersensor und gibt dieses zurück

        // bei fehler mit entsprechender fehlermeldung beenden

        // diese methode in init beim prüfen der id verwenden

        }
    }

}   