# Nästa runda – buggar och principer (från granskning 2026-12-04)

Principer (gäller alltid):
- Allt genereras (inga specialfall per bild); vektor (SVG) sparas, aldrig PNG; få punkter per form.
- Inget snett perspektiv som standard (bara i särskilda fall, t.ex. kaos/våld, och då lite).
- Fysik: människor står PÅ marken bakom en förgrundslinje, sitter PÅ något, svävar aldrig.
- Läsordning: berättartext → talbubbla; huvuden får aldrig kapas; rutor får göras större (sidantalet är fritt).
- Sök hur serietecknare gör (som inspiration, inte facit) innan en ny lösning byggs.

Buggar att fixa (med exempel från granskningen):
1. Stående pose bakifrån/framifrån ser onaturlig ut (armar stela, hela figuren som en kloss). Studera kontrapost/viktfördelning online.
2. Gång: benen spretar i ett stort A, ser ut som ett kliv. Gör en riktig gångcykel (kortare steg, knä böjt, höften följer) – använd `serieverk animera` och välj bästa bilden automatiskt.
3. Händer (öppen hand) ser läskiga ut: fingrarna som separata korvar. Gör hand efter serieguider: vante + 1–2 fingrar avskilda, tumme som kil, färre linjer.
4. Talbubblornas svans blir för lång när talaren står långt bort (och går ibland över andra personer) → flytta bubblan till talaren eller byt utsnitt; svans max ~0,3 × rutans höjd, aldrig över ett annat huvud.
5. Text och bubbla konkurrerar; bubbla utanför rutan; huvuden kapas av textrutor → mät och gör rutan större/ändra utsnitt.
6. Snett perspektiv (lutning, "sned") används för ofta, t.ex. liknelsen om vinsäckar → bara vid våld/kaos.
7. Liknelser: föremål klistras in utan perspektiv (bägare på stranden, ett stort äpple, en sol med strålar). Bygg en "liknelsescen": berättaren/Jesus talar, och liknelsen visas som en egen bild (tanke-/berättarruta) med föremålen i rätt skala och miljö.
8. Sittande: folk sitter i luften → måste sitta på stenbänk/pall/marken (lägg till sittyta automatiskt).
9. Förgrundsregeln: en linje (markplan) som personer inte får korsa; ingen står "i" vattnet eller över floden (Jordan-bilden) om inte texten säger det.
10. Jerusalem (stadsvy): murens torn har fel tjocklek/sidor; husen behöver mer variation, gator, folk.
11. Vass: svarta tjocka streck (extra kontur) – ta bort konturfiltret på tunna former.
12. Saker blir onödigt stora (fisk och bröd större än personerna) → verklig storlek per föremål även när det är "insert".
13. Gruppbilder: tre identiska personer i rad, stora tomma golv → tätare komposition, variation, närmare kamera.
14. Bakifrån: huvudet är en platt oval; ge hår/nacke och öron.

Redan klart (v2.12): handlingssystem (bibel/data/handlingar.tsv), besatt-skugga, synagoga, 31 personer, ljusregel, perspektivregel, etableringsbilder, Markus som HTML.
