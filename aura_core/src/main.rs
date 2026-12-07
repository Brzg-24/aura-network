use std::collections::HashMap;

struct AuraAgi {
    cuzdanlar: HashMap<String, f64>,
    anlik_fiyat: f64,
}

impl AuraAgi {
    fn yeni() -> Self {
        let mut cuzdanlar = HashMap::new();
        cuzdanlar.insert("Kurucu_Hazine".to_string(), 750753.41);
        cuzdanlar.insert("Sunucu_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Likidite_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Sadakat_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Borsa_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Ahmet".to_string(), 150.0);
        cuzdanlar.insert("Mehmet".to_string(), 75.0);

        AuraAgi {
            cuzdanlar,
            anlik_fiyat: 12.0,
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
            *self.cuzdanlar.get_mut("Sadakat_Havuzu").unwrap() += sadakat_payi;
            *self.cuzdanlar.get_mut("Kurucu_Hazine").unwrap() += kurucu_payi;

            println!("🚨 ALARM! Fiyat ({}$) 10 Dolar altinda! %90 Anti-Dump Kalkani Calisti!", self.anlik_fiyat);
            println!("   -> Borsa Havuzuna Giden (Net Satis): {:.2} $AURA", saticiya_kalan);
            println!("   -> Sunuculara (%40)     : +{:.2} $AURA", sunucu_payi);
            println!("   -> Likiditeye (%30)     : +{:.2} $AURA", likidite_payi);
            println!("   -> Sadakat Havuzu (%20) : +{:.2} $AURA", sadakat_payi);
            println!("   -> Kurucu Hazine (%10)  : +{:.2} $AURA", kurucu_payi);
        } else {
            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += miktar;
            println!("✅ GUVENLI ISLEM (Fiyat: {}$): {} -> {} ({:.2} $AURA) | Gas Ucreti: 0", self.anlik_fiyat, gonderen, alici, miktar);
        }
    }
}

fn main() {
    let mut ag = AuraAgi::yeni();
    println!("--- TEST 1: FIYAT 12 DOLAR (HUZUR MODU) ---");
    ag.transfer_ve_satis("Ahmet", "Mehmet", 50.0, false);

    println!("\n--- TEST 2: FIYAT 8 DOLARA DUSTU (KRIZ VE KORUMA MODU) ---");
    ag.anlik_fiyat = 8.0;
    ag.transfer_ve_satis("Ahmet", "Borsa_Havuzu", 100.0, true);
}
