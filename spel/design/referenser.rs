//! SEED: referenserna (2026-12-23: "Gör en stor pratbubbla och rym drömmen i den, kalla det för referens. Ha en drömsk effekt").
//! När den som talar berättar om någon ur Skriften öppnas en stor drömbubbla med den scenen i. Vilka verser: `referens NAMN` i design/hand/BOK.rs.
//! Gud syns aldrig: när han talar till någon är det bara ljus. (Parallellställen är något annat, en fotnot som kanske kommer senare.)
//! En rad: namn · ton · mark · figurer (id ur lib/dockor, namnet under, x, pose, åt höger 1 / vänster -1) · saker (id, x, y upp, cm hög) · ljus uppifrån på x
use crate::{rigg::Klipp::{self, *}, referens::{Ref, Ton::*, Mark::*, Form::*}};
type F = (&'static str, &'static str, f32, Klipp, f32);
const fn r(namn: &'static str, ton: crate::referens::Ton, mark: crate::referens::Mark, fig: &'static [F], sak: &'static [(&'static str, f32, f32, f32)], ljus: Option<f32>) -> Ref { Ref { namn, ton, mark, fig, sak, ljus, form: Moln } }
const fn form(form: crate::referens::Form, r: Ref) -> Ref { Ref { form, ..r } }
pub const REFERENSER: &[Ref] = &[
    r("profeterna", Guld, Golv, &[("isaiah", "Jesaja", -95.0, Sta, 1.0), ("jeremiah", "Jeremia", 95.0, Sta, -1.0)], &[("scroll", -10.0, 0.0, 34.0)], None),
    r("david", Gryning, Kullar, &[("david", "David", -30.0, Sta, 1.0)], &[("sheep", 95.0, 0.0, 80.0), ("lamb", 165.0, 8.0, 50.0), ("harp", -120.0, 0.0, 70.0)], None),
    // 1 Mos 15: han ser upp mot stjärnorna
    r("abraham", Natt, Kullar, &[("abraham", "Abraham", -40.0, BeLyft, 1.0)], &[("tent", 170.0, 16.0, 112.0)], None),
    r("davids psalm", Gryning, Kullar, &[("david", "David", -20.0, Knaboja, 1.0)], &[("harp", 85.0, 0.0, 74.0)], Some(-10.0)),
    r("abraham och sara", Natt, Kullar, &[("abraham", "Abraham", -80.0, Sta, 1.0), ("sarah", "Sara", 45.0, Sta, -1.0)], &[("tent", 195.0, 16.0, 112.0)], None),
    r("abraham och isak", Gryning, Kullar, &[("abraham", "Abraham", -75.0, Rora, 1.0), ("isaac", "Isak", 25.0, Sta, -1.0)], &[("tent", 190.0, 16.0, 112.0)], None),
    // 1 Mos 3
    form(Ram, r("adam", Skymning, Lund, &[("adam", "Adam", -95.0, Sta, 1.0), ("eve", "Eva", 105.0, Ge, -1.0)], &[], None)),
    r("adam till mose", Skymning, Kullar, &[("adam", "Adam", -105.0, Sta, 1.0), ("moses", "Mose", 95.0, Sta, -1.0)], &[], None),
    r("mose och lagen", Guld, Berg, &[("moses", "Mose", -25.0, Bara, 1.0)], &[("tablet", 62.0, 0.0, 66.0)], Some(-10.0)),
    r("mose", Guld, Berg, &[("moses", "Mose", -20.0, Knaboja, 1.0)], &[], Some(5.0)),
    r("rebecka", Gryning, Kullar, &[("rebekah", "Rebecka", -70.0, Sta, 1.0), ("isaac", "Isak", 70.0, Sta, -1.0)], &[("tent", 205.0, 16.0, 112.0)], None),
    r("jakob och esau", Skymning, Kullar, &[("jacob", "Jakob", -95.0, Sta, 1.0), ("esau", "Esau", 100.0, Sta, -1.0)], &[], None),
    form(Ruta, r("farao", Guld, Golv, &[("moses", "Mose", -115.0, Peka, 1.0), ("pharaoh", "Farao", 95.0, Sta, -1.0)], &[], None)),
    r("hosea", Skymning, Kullar, &[("prophet", "Hosea", -20.0, Tala, 1.0)], &[], None),
    form(Rulle, r("jesaja", Skymning, Kullar, &[("isaiah", "Jesaja", -20.0, Tala, 1.0)], &[], None)),
    r("elia", Skymning, Berg, &[("elijah", "Elia", -10.0, Knaboja, 1.0)], &[("altar-stone", 125.0, 0.0, 78.0), ("raven", -150.0, 120.0, 34.0)], None),
    // 1 Kung 19:18
    r("de sjutusen", Gryning, Berg, &[("man", "", -170.0, BeLyft, 1.0), ("servant", "", -108.0, Sta, 1.0), ("young-man", "", -46.0, BeLyft, 1.0), ("disciple", "", 16.0, Sta, 1.0), ("fisherman", "", 78.0, BeLyft, -1.0), ("shepherd", "", 140.0, Sta, -1.0)], &[], Some(0.0)),
    r("fäderna", Natt, Kullar, &[("abraham", "Abraham", -125.0, Sta, 1.0), ("isaac", "Isak", 0.0, Sta, 1.0), ("jacob", "Jakob", 110.0, Sta, -1.0)], &[("tent", 210.0, 16.0, 112.0)], None),
];
