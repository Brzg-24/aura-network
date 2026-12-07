use std::collections::HashMap;

struct AuraAgi {
    cuzdanlar: HashMap<String, f64>,
    anlik_fiyat: f64,
    kurucu_kilitli: f64,
    otonom_kilitli: f64,
}

impl AuraAgi {
    fn yeni() -> Self {
        let mut cuzdanlar = HashMap::new();
        cuzdanlar.insert("Kurucu_Hazine".to_string(), 750753.41);
        cuzdanlar.insert("Sunucu_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Likidite_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Gelistirici_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Yeni_Airdrop_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Guvenlik_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Borsa_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Ahmet".to_string(), 150.0);
        cuzdanlar.insert("Mehmet".to_string(), 75.0);

        AuraAgi {
            cuzdanlar,
            anlik_fiyat: 12.0,
            kurucu_kilitli: 2252260.23, // 12 ay kilitli kurucu payi
            otonom_kilitli: 9009040.92, // 15 yil (180 ay) kilitli otonom kasa
        }
    }

    fn transfer_ve_satis(&mut self, gonderen: &str, alici: &str, miktar: f64, satis_mi: bool) {
        let gonderen_bakiye = *self.cuzdanlar.get(gonderen).unwrap_or(&0.0);
        if gonderen_bakiye < miktar {
            println!("❌ HATA: {} cuzdaninda yetersiz bakiye!", gonderen);
            return;
        }

        if self.anlik_fiyat < 10.0 && satis_mi {
            let ceza = miktar * 0.90;
            let saticiya_kalan = miktar - ceza;

            let sunucu_payi = ceza * 0.40;
            let likidite_payi = ceza * 0.30;
            let sadakat_payi = ceza * 0.20;
            let kurucu_payi = ceza * 0.10;

            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += saticiya_kalan;
            *self.cuzdanlar.get_mut("Sunucu_Havuzu").unwrap() += sunucu_payi;
            *self.cuzdanlar.get_mut("Likidite_Havuzu").unwrap() += likidite_payi;
            *self.cuzdanlar.get_mut("Kurucu_Hazine").unwrap() += kurucu_payi;

            // Adil Kural: Satan kisi omur boyu yasaklanmaz ama BU ISLEMDEKI odulden yararlanamaz.
            // Odulun tamami satmayan sadik kullanici Mehmet'e gider!
            *self.cuzdanlar.get_mut("Mehmet").unwrap() += sadakat_payi;

            println!("🚨 ALARM! Fiyat ({}$) 10 Dolar altinda! %90 Anti-Dump Kalkani Calisti!", self.anlik_fiyat);
            println!("   -> {} cezasini odedi, bu turun odulunu kacirdi (Omur boyu yasak yok).", gonderen);
            println!("   -> Sadik Kullanici Mehmet'e dogrudan +{:.2} $AURA odul yatti!", sadakat_payi);
        } else {
            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += miktar;
            println!("✅ GUVENLI ISLEM (Fiyat: {}$): {} -> {} ({:.2} $AURA) | Gas: 0", self.anlik_fiyat, gonderen, alici, miktar);
        }
    }

    fn aylik_otonom_kilit_ac(&mut self, ay: u32) {
        println!("\n⏳ --- {}. AY ZAMANLAYICISI CALISTI (OTONOM DAGITIM) ---", ay);
        
        // 1. Kurucu Kilit Acilimi (Ilk 12 ay boyunca)
        if ay <= 12 && self.kurucu_kilitli > 0.0 {
            let kurucu_aylik = 187688.35;
            self.kurucu_kilitli -= kurucu_aylik;
            *self.cuzdanlar.get_mut("Kurucu_Hazine").unwrap() += kurucu_aylik;
            println!("👤 Kurucu Aylik Payi Acildi: +{:.2} $AURA", kurucu_aylik);
        }

        // 2. 15 Yillik (180 Ay) Otonom Buyume Kasasi Acilimi
        if ay <= 180 && self.otonom_kilitli > 0.0 {
            let otonom_aylik = 50050.23;
            self.otonom_kilitli -= otonom_aylik;

            let likidite = otonom_aylik * 0.40;
            let gelistirici = otonom_aylik * 0.30;
            let yeni_airdrop = otonom_aylik * 0.20;
            let guvenlik = otonom_aylik * 0.10;

            *self.cuzdanlar.get_mut("Likidite_Havuzu").unwrap() += likidite;
            *self.cuzdanlar.get_mut("Gelistirici_Havuzu").unwrap() += gelistirici;
            *self.cuzdanlar.get_mut("Yeni_Airdrop_Havuzu").unwrap() += yeni_airdrop;
            *self.cuzdanlar.get_mut("Guvenlik_Havuzu").unwrap() += guvenlik;

            println!("🤖 Otonom Kasa ({:.2} $AURA) Insan Eli Degmeden Dagitildi:", otonom_aylik);
            println!("   -> Likidite (%40)    : +{:.2} $AURA", likidite);
            println!("   -> Gelistirici (%30) : +{:.2} $AURA", gelistirici);
            println!("   -> Yeni Airdrop (%20): +{:.2} $AURA", yeni_airdrop);
            println!("   -> Guvenlikci (%10)  : +{:.2} $AURA", guvenlik);
        }
    }
}

fn main() {
    let mut ag = AuraAgi::yeni();
    
    // Kriz aninda satis testi
    ag.anlik_fiyat = 8.0;
    ag.transfer_ve_satis("Ahmet", "Borsa_Havuzu", 100.0, true);

    // 1. Ayin sonunda sistemin otomatik kilit acilimi testi
    ag.aylik_otonom_kilit_ac(1);
}
