fn main() {
    let toplam_arz: f64 = 27300124.00;
    let halk_airdrop = toplam_arz * 0.49;
    let otonom_kasa = toplam_arz * 0.33;
    let kurucu_payi = toplam_arz * 0.11;
    let sunucu_payi = toplam_arz * 0.07;

    println!("=========================================");
    println!("🌟 AURA NETWORK ($AURA) CEKIRDEK SISTEMI 🌟");
    println!("=========================================");
    println!("Toplam Sabit Arz : {:.2} $AURA", toplam_arz);
    println!("Halk Airdrop (%49): {:.2} $AURA", halk_airdrop);
    println!("Otonom Kasa (%33) : {:.2} $AURA", otonom_kasa);
    println!("Kurucu Payi (%11) : {:.2} $AURA", kurucu_payi);
    println!("Sunucu Payi (%7)  : {:.2} $AURA", sunucu_payi);
    println!("=========================================");
    println!("✅ Sistem kurallari basariyla muhurlendi!");
}
