use std::collections::{HashMap, HashSet};

struct AuraAgi {
    cuzdanlar: HashMap<String, f64>,
    dogrulanmis_kimlikler: HashSet<String>,
    anlik_fiyat: f64,
    halk_airdrop_havuzu: f64,
    kurucu_kilitli: f64,
    otonom_kilitli: f64,
}

impl AuraAgi {
    fn yeni() -> Self {
        let mut cuzdanlar = HashMap::new();
        cuzdanlar.insert("Kurucu_Hazine".to_string(), 750753.41);
        cuzdanlar.insert("Likidite_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Gelistirici_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Yeni_Airdrop_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Guvenlik_Havuzu".to_string(), 0.0);
        cuzdanlar.insert("Borsa_Havuzu".to_string(), 0.0);

        AuraAgi {
            cuzdanlar,
            dogrulanmis_kimlikler: HashSet::new(),
            anlik_fiyat: 12.0,
            halk_airdrop_havuzu: 14332565.10, // %52.5 Halk Airdrop
            kurucu_kilitli: 2252260.23,      // 12 ay kilitli kurucu payi
            otonom_kilitli: 9964545.26,      // 15 yil (180 ay) kilitli otonom kasa (%36.5)
        }
    }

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
            *self.cuzdanlar.get_mut("Likidite_Havuzu").unwrap() += ceza * 0.50; // %50 Likidite
            *self.cuzdanlar.get_mut("Ayse").unwrap() += ceza * 0.30;            // %30 Sadik Topluluk
            *self.cuzdanlar.get_mut("Kurucu_Hazine").unwrap() += ceza * 0.20;   // %20 Kurucu

            println!("🚨 ALARM! Fiyat ({}$) 10 Dolar altinda! %90 Ceza kesildi (%50 Likidite, %30 Sadakat, %20 Kurucu).", self.anlik_fiyat);
        } else {
            *self.cuzdanlar.get_mut(gonderen).unwrap() -= miktar;
            *self.cuzdanlar.get_mut(alici).unwrap() += miktar;
            println!("✅ GUVENLI ISLEM (Fiyat: {}$): {} -> {} ({:.2} $AURA) | Aura Komisyonu: %0 (Sadece Solana Ag Ucreti)", self.anlik_fiyat, gonderen, alici, miktar);
        }
    }

    fn aylik_otonom_kilit_ac(&mut self, ay: u32) {
        if ay <= 180 && self.otonom_kilitli > 0.0 {
            let otonom_aylik = 55358.58;
            self.otonom_kilitli -= otonom_aylik;
            *self.cuzdanlar.get_mut("Likidite_Havuzu").unwrap() += otonom_aylik * 0.40;
            *self.cuzdanlar.get_mut("Gelistirici_Havuzu").unwrap() += otonom_aylik * 0.30;
            *self.cuzdanlar.get_mut("Yeni_Airdrop_Havuzu").unwrap() += otonom_aylik * 0.20;
            *self.cuzdanlar.get_mut("Guvenlik_Havuzu").unwrap() += otonom_aylik * 0.10;
            println!("🤖 {}. AY OTONOM KASA ({:.2} $AURA) OTOMATIK DAGITILDI!", ay, otonom_aylik);
        }
    }
}

fn main() {
    let mut ag = AuraAgi::yeni();
    ag.airdrop_talep_et("Ayse", "KIMLIK_001");
    ag.airdrop_talep_et("Ali", "KIMLIK_002");
    ag.anlik_fiyat = 8.5;
    ag.transfer_ve_satis("Ali", "Borsa_Havuzu", 50.0, true);
    ag.aylik_otonom_kilit_ac(1);
}
