//! Scen i 3D (2,5D): varje ruta är ett rum med markplan, personer och föremål i meter, och en kamera.
//! Koordinater: X = höger (m), Y = upp (m), Z = djup från kameran (m). Kameran tittar rakt fram (vågrätt),
//! så horisonten ligger på kamerans höjd och fötter längre bort hamnar närmare horisonten.
//! Projektion (hålkamera): skärm-x = cx + f·X/Z, fot-y = horisont + f·H/Z, höjd = f·h/Z, där H = kamerans höjd.
//! Kalibrering mot rutan: på djupet Z = 1 står fötterna på rutans markrad och 1 m är `f` pixlar (ppm),
//! därför blir kamerans höjd H = (markrad - horisont) / f. Allt som står på marken följer då samma perspektiv,
//! oavsett hur många som ska få plats: blir raden för bred flyttas gruppen BAKÅT (Z ökar) i stället för att krympas
//! på samma markrad, vilket var det som gav dvärgar och jättar.
//! Ingen 3D-motor: bara den här matten (glam behövs inte för så här lite).

/// Kameran för en ruta.
#[derive(Clone, Copy, Debug)]
pub struct Kamera { pub f: f32, pub hojd: f32, pub cx: f32, pub horisont: f32 }

impl Kamera {
    /// Kamera kalibrerad mot rutan: f = pixlar per meter på djupet 1, markrad och horisont i pixlar.
    pub fn ny(f: f32, markrad: f32, horisont: f32, bw: f32) -> Kamera {
        Kamera { f, hojd: ((markrad - horisont) / f).max(0.05), cx: bw / 2.0, horisont }
    }
    /// En punkt på marken (X, Z) och en höjd h → skärm-x, fot-y och höjd i pixlar.
    pub fn projicera(&self, x: f32, z: f32, h: f32) -> (f32, f32, f32) {
        let z = z.max(0.05);
        (self.cx + self.f * x / z, self.horisont + self.f * self.hojd / z, self.f * h / z)
    }
    /// Hur brett (m) kameran ser på djupet z, givet rutans bredd i pixlar.
    pub fn synlig_bredd(&self, z: f32, bw: f32) -> f32 { bw * z / self.f }
}

/// Lägger ut en rad längs X: varje sak har en bredd (m) och ett avstånd till nästa (m). Raden centreras kring 0.
pub fn rad_x(bredder: &[f32], glapp: &[f32]) -> Vec<f32> {
    let mut x = 0.0;
    let mut ut = Vec::with_capacity(bredder.len());
    for (i, b) in bredder.iter().enumerate() {
        ut.push(x + b / 2.0);
        x += b + glapp.get(i).copied().unwrap_or(0.0);
    }
    let tot = x - glapp.last().copied().unwrap_or(0.0);
    ut.iter().map(|v| v - tot / 2.0).collect()
}

/// Djupet som behövs för att en rad på `tot` meter ska få plats i `andel` av rutans bredd.
pub fn djup_for(kam: &Kamera, tot: f32, bw: f32, andel: f32) -> f32 {
    (tot / (kam.synlig_bredd(1.0, bw) * andel)).max(1.0)
}

/// Stabil sida i en scen (180-gradersregeln): samma person hamnar på samma sida i alla rutor på samma ort.
pub fn sidrang(ort: &str, namn: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in ort.bytes().chain([b'|']).chain(namn.bytes()) { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
    h
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn perspektiv_foljer_djupet() {
        let k = Kamera::ny(100.0, 500.0, 300.0, 800.0);
        let (_, y1, h1) = k.projicera(0.0, 1.0, 1.7);
        let (_, y2, h2) = k.projicera(0.0, 2.0, 1.7);
        assert!((y1 - 500.0).abs() < 0.01 && (h1 - 170.0).abs() < 0.01);
        // dubbelt så långt bort: halva höjden och halva avståndet till horisonten
        assert!((h2 - 85.0).abs() < 0.01 && (y2 - 400.0).abs() < 0.01);
    }
    #[test]
    fn raden_ar_centrerad() {
        let x = rad_x(&[0.5, 0.5], &[1.0, 0.0]);
        assert!((x[0] + 0.75).abs() < 1e-5 && (x[1] - 0.75).abs() < 1e-5);
    }
}
