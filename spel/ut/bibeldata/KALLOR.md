# Källor och licenser för bibeldatan

- **Theographic Bible Metadata**, Robert Rouse m.fl. – CC BY-SA 4.0. Tabellerna `person`, `plats`, `handelse`, `vers_person`, `vers_plats`, `vers_grupp` i `lib/bibeldata.sqlite` bygger på den och delas under samma licens.
- **STEPBible Data** (TIPNR, och TAHOT för talare i GT), Tyndale House Cambridge, STEPBible.org – CC BY 4.0.
- **OpenBible.info Bible Geocoding Data** – CC BY 4.0. Fotona har var sitt upphov (kolumnen `kredit`).
- **MACULA Greek Linguistic Datasets**, Biblica / Clear Bible – CC BY 4.0 (talare i NT, tabellen `talare_nt`).

Zip-filerna ligger utanför repot (`../../bibel/kalla/oppna`); allt här byggs om av `rsk gen/bibeldata.rs`.
