// SEED: ritordningen för en figur i profil (tittar åt +x), längst bak först. rigg::rita_person ritar delarna
// i exakt den här ordningen – ordningen bestäms här, inte i koden.
//
// Källor (hämtade 2026-12-04; kontrollerade mot varandra, alla tre säger samma sak om principen):
//  [TB]  Toon Boom Harmony, "Ordering the Layers": det översta lagret visas framför de andra; i en hierarki kan en del
//        (t.ex. handen) behöva visas framför sin förälder.
//  [SP]  Spine (Esoteric Software): ritordningen är en uttrycklig lista av "slots"; kläder som ska ligga över en annan
//        del (stövlar över byxor) behöver en egen plats i listan; exemplet börjar med "cape_back" längst bak.
//  [GD]  Godot, "Cutout animation": den bortre armen ska visas bakom höften och bålen.
// Det som följer av kläderna själva (inte av programmen): en tunika eller ett höftskynke täcker låren, så båda benen
// ritas FÖRE plagget och syns bara nedanför fållen; ärmen är en del av plagget och täcker överarmen; en mantel som
// hänger över axlarna har en del bakom kroppen och en del framför.
pub const LAGER: &[(&str, &str)] = &[
    ("mantel_bak",  "manteln bakom ryggen [SP cape_back]"),
    ("bakre_arm",   "bortre armen bakom bålen [GD]"),
    ("bakre_ben",   "bortre benet, under plagget"),
    ("bar_kropp",   "bar överkropp (bara den som bär trasor)"),
    ("framre_ben",  "närmre benet, också under plagget – syns bara nedanför fållen"),
    ("plagg",       "tunika med bälte, eller höftskynke: täcker låren"),
    ("mantel_fram", "mantelns del över den närmre axeln"),
    ("hals",        "halsen"),
    ("huvud",       "huvud, hår, ansikte, huvudbonad"),
    ("borda",       "det som bärs på huvudet eller axeln"),
    ("framre_arm",  "närmre armen framför kropp och ansikte (handen till munnen syns) [TB]"),
];
