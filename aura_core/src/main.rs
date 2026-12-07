use std::collections::{HashMap, HashSet};

struct AuraAgi {
    cuzdanlar: HashMap<String, f64>,
    dogrulanmis_kimlikler: HashSet<String>, // Coklu cuzdan (Sybil) engeli icin
    anlik_fiyat: f64,
    halk_airdrop_havuzu: f64,
    kurucu_kilitli: f64,
    otonom_kilitli: f64,
    sunucu_kilitli: f64,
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

        AuraAgi {
            cuzdanlar,
            dogrulanmis_kimlikler: HashSet::new(),
            anlik_fiyat: 12.0,
            halk_airdrop_havuzu: 13377060.76, // %49 Halk Airdrop
            kurucu_kilitli: 2252260.23,      // 12 ay kilitli kurucu payi
            otonom_kilitli: 9009040.92,      // 15 yil (180 ay) kilitli otonom kasa
            sunucu_kilitli: 1911008.68,      // 10 yil kilitli sunucu emekcileri havuzu
        }
    }

    // 1. HALK AIRDROP VE INSANLIK KANITI (SYBIL ENGELI)
    fn airdrop_talep_et(&mut self, cuzdan_adi: &str, insanlik_kimlik_kodu: &str) {
        if self.dogrulanmis_kimlikler.contains(insanlik_kimlik_kodu) {
            println!("🛡️ SYBIL ENGELI: '{}' kimligi daha once airdrop aldi! Sahte cuzdan ({}) reddedildi.", insanlik_kimlik_kodu, cuzdan_adi);
            return;
        }

        let kisi_basi_limit = 75.0;
        if self.halk_airdrop_havuzu >= kisi_basi_limit {
            self.halk_airdrop_havuzu -= kisi_basi_limit;
            self.dogrulanmis_kimlikler.insert(insanlik_kimlik_kodu.to_string());
            self.cuzdanlar.insert(cuzdan_adi.to_string(), kisi_basi_limit);
            println!("🎁 ADIL AIRDROP: {} ({}) dogrulandi ve {:.2} $AURA kazandi!", cuzdan_adi, insanlik_kimlik_kodu, kisi_basi_limit);
        }
    }

    // 2. TRANSFER VE 10 DOLAR KORUMA KALKANI
    fn transfer_ve_satis(&mut self, gonderen: &str, alici: &str, miktar: f64, satis_mi: bool) {
        let gonderen_bakiye = *self.cuzdanlar.get(gonderen).unwrap_or(&0.0);
        if gonderen_bakiye < miktar {
            println!("❌ HATA: {} cuzdaninda yetersiz bakiye!", gonderen);
            return;
        }

        if self.anlik_fiyat < 10.0 && satis_mi {
            let ceza = miktar * 0.90;
            let saticiya_kalan = miktar - ceza;

            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += saticiya_kalan;
            *self.cuzdanlar.get_mut("Sunucu_Havuzu").unwrap() += ceza * 0.40;
            *self.cuzdanlar.get_mut("Likidite_Havuzu").unwrap() += ceza * 0.30;
            *self.cuzdanlar.get_mut("Kurucu_Hazine").unwrap() += ceza * 0.10;
            *self.cuzdanlar.get_mut("Ayse").unwrap() += ceza * 0.20; // Sadik kullanici odulu

            println!("🚨 ALARM! Fiyat ({}$) 10 Dolar altinda! %90 Ceza kesildi, sadik kullanici Ayse'ye +{:.2} $AURA odul gitti!", self.anlik_fiyat, ceza * 0.20);
        } else {
            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += miktar;
            println!("✅ GUVENLI ISLEM (Fiyat: {}$): {} -> {} ({:.2} $AURA) | Gas: 0", self.anlik_fiyat, gonderen, alici, miktar);
        }
    }

    // 3. YILLIK SUNUCU EMEKCILERI (VALIDATOR) MAAS MOTORU
    fn yillik_sunucu_odulu_dagit(&mut self, yil: u32) {
        let toplam_sunucu_havuzu = 1911008.68;
        let yillik_odul = match yil {
            1 | 2 => (toplam_sunucu_havuzu * 0.40) / 2.0, // Ilk 2 yil %40 (Yillik 382.201,74)
            3 | 4 => (toplam_sunucu_havuzu * 0.25) / 2.0,
            5 | 6 => (toplam_sunucu_havuzu * 0.15) / 2.0,
            7 | 8 => (toplam_sunucu_havuzu * 0.12) / 2.0,
            9 | 10 => (toplam_sunucu_havuzu * 0.08) / 2.0,
            _ => 0.0,
        };

        if yillik_odul > 0.0 && self.sunucu_kilitli >= yillik_odul {
            self.sunucu_kilitli -= yillik_odul;
            *self.cuzdanlar.get_mut("Sunucu_Havuzu").unwrap() += yillik_odul;
            println!("🖥️ {}. YIL SUNUCU EMEKCILERI MAASI: +{:.2} $AURA dagitildi!", yil, yillik_odul);
        }
    }
}

fn main() {
    let mut ag = AuraAgi::yeni();

    println!("--- 1. ADIL AIRDROP VE SAHTE CUZDAN TESTI ---");
    ag.airdrop_talep_et("Ayse", "KIMLIK_001");
    ag.airdrop_talep_et("Ali_Ana_Cuzdan", "KIMLIK_002");
    ag.airdrop_talep_et("Ali_Sahte_Cuzdan_2", "KIMLIK_002"); // Ayni kimlikle 2. kez deniyor!

    println!("\n--- 2. KRIZ ANINDA SATIS VE SADAKAT ODULU ---");
    ag.anlik_fiyat = 7.5;
    ag.transfer_ve_satis("Ali_Ana_Cuzdan", "Borsa_Havuzu", 50.0, true);

    println!("\n--- 3. SUNUCU EMEKCILERI YILLIK ODUL DAGITIMI ---");
    ag.yillik_sunucu_odulu_dagit(1);
}
