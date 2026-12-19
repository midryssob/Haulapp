# MidrySC – desktopová aplikace pro Windows

Evidence hauling kontraktů, plánovač trasy, rafinace a salvage pro Star Citizen – systémy **Stanton, Pyro a Nyx**, zabalené jako samostatná aplikace pro Windows (Tauri 2). Do verze 1.8 se aplikace jmenovala **Hauling Pyro**; identifikátor aplikace (`cz.haulingpyro.app`) zůstal, takže data i automatické aktualizace pokračují.

Neoficiální fanouškovský nástroj, bez vazby na Cloud Imperium Games ani Roberts Space Industries. Lokace, výtahy, vzdálenosti, bonusy rafinérií a ceny: Powered by UEX (uexcorp.space).

## Systémy (od 2.0.0)
- Katalog míst: Pyro (stanice i outposty), Stanton a Nyx (stanice a města podle UEX).
- Trasa napříč systémy přes jump pointy (Pyro ↔ Stanton, Pyro ↔ Nyx, Stanton ↔ Nyx); čas skoku nastavitelný v Nastavení.
- Mapa s přepínačem systému; rafinérie, bonusy výtěžnosti a výkupní ceny RMC/CMAT ve všech systémech.
- Data UEX se do aplikace ukládají při vývoji (viz `scripts/`), aplikace za běhu UEX nevolá.

## Co desktopová verze přidává oproti webové
- Vlastní okno a ikona, instalátor (.exe / .msi).
- **Navrchu**: tlačítko v horní liště drží okno nad ostatními, i nad hrou v režimu *Borderless*.
- Data se průběžně ukládají do souboru `%APPDATA%\cz.haulingpyro.app\hauling-pyro.json`.
- Záloha jedním tlačítkem do složky Dokumenty, obnova z libovolného souboru zálohy.
- **Načíst kontrakt z Game.log** (záložka Kontrakty): předvyplní zadavatele, typ, max. box a všechna místa nakládky i vykládky (i kontrakty typu *Multi→Single* a *Single→Multi*). Místa se poznají podle polohy značek; aplikace má výchozí katalog míst v Pyru a učí se další – z kontraktů, kde je log jmenuje, a z míst, která ručně opravíš. Množství SCU zapisuje hra jen u kontraktu, který byl při přijetí **sledovaný (tracked)**; u více nakládek uvádí jen celkový součet (aplikace ho rozdělí rovnoměrně k úpravě). Odměnu a časový limit hra do logu nezapisuje.
- **Grafické styly (od 2.2.0)**: Popel Pyra, Černá a oranžová, Tmavě modrá → blankytná a HUD inspirovaný mobiGlasem, každý světlý i tmavý; přepínač v záhlaví a v Nastavení.
- **Mapy (od 2.1.0)**: velké mapy Stantonu, Pyra a Nyxu s filtry služeb (rafinérie, nákladní centrum/výtah, nemocnice, opravy, ubytování) a detailem míst; schémata přistávacích zón Lorville, Area18, New Babbage, Orison a Levski (podle Star Citizen Wiki).
- **Salvage (od 1.8.0)**: výpravy (Vulture, MOTH) – RMC a stavební materiál, prodeje, náklady, zisk za hodinu, s telemetrií čas v režimu salvage; RMC rovnou do trasy k výkupu, stavební materiál do rafinace (CMAT), srovnání lodí, orientační výkupní ceny v Pyru (UEX).
- **Rafinace (od 1.7.0)**: evidence zakázek v rafinérii – odpočet do dokončení, oznámení Windows, bonusy výtěžnosti rafinérií v Pyru (UEX), srovnání metod, převod hotové zakázky do trasy jako vlastní náklad, prodej a zisk.
- **Sledování hry (od 1.6.0, Star Citizen Alpha 5.0+)**: napojení na oficiální telemetrii hry. Nová záložka *Sledování* ukazuje sledovaný kontrakt (aktuální cíl, splněné cíle, odpočet), polohu, quantum skok (cíl, čas do příletu, zbývající vzdálenost), palivo a zůstatek aUEC; měří *běhy* (skutečný výdělek a aUEC/h). U haulingu je to jen doplněk: na Trase ukáže polohu ze hry a upozorní, když quantum skok míří jinam než na další zastávku; sledovaný kontrakt jde převzít do evidence; aplikace měří rychlost QT lodi pro výpočet trasy. Podrobnosti níže.
- **Vzhled**: světlý, tmavý nebo podle nastavení Windows (Nastavení → Vzhled).
- **Návod** (poslední záložka): popis všech funkcí, tipy a seznam změn ve verzích. Při vydání verze, která mění funkce, se aktualizuje i návod (konstanta `GUIDE_VER` a sekce „Změny ve verzích“ v `src/index.html`).

## Telemetrie hry – co aplikace dělá s daty
- **Zapnutí** je na hráči: ve hře *Options → Comms, FOIP, VR & Head Tracking → Game Telemetry = Yes*, passphrase (*Game Telemetry Passphrase*) se vloží v aplikaci v Nastavení. Bez toho se aplikace ke hře nepřipojí.
- Aplikace se připojuje jen k počítači, na kterém běží (`127.0.0.1`, port 2942 nebo podle Nastavení).
- Data **jen čte**. Nepoužívá ovládání hry (`TriggerGameAction`), nic neautomatizuje a nemění herní soubory.
- Používá jen to, co zobrazuje: polohu, sledovaný kontrakt, stav quantum skoku, palivo a zůstatek aUEC. Neodesílá je nikam, ani autorovi.
- **Uchovává:** historii naposledy sledovaných kontraktů (max. 40), běhy (max. 100), měření rychlosti QT (max. 60) a ručně spárovaná místa – v datovém souboru aplikace v počítači. Smažeš je v *Nastavení → Telemetrie hry → Smazat uloženou historii*, nebo celým smazáním dat aplikace. Passphrase je ve Správci přihlašovacích údajů Windows, smažeš ji tlačítkem *Smazat passphrase*.
- **Omezení:** rozhraní je nové a CIG ho může s patchem hry měnit. Nedává seznam všech přijatých kontraktů, nesledované kontrakty ani obsah nákladového prostoru – proto zůstává načítání z Game.log.
- **Podpora a ochrana dat:** hlášení chyb a dotazy přes [Issues tohoto repozitáře](https://github.com/midryssob/Haulapp/issues).
- Používá Star Citizen SDK od Cloud Imperium Games pod licencí *Star Citizen Developer Terms and Licence* – viz `THIRD_PARTY.md` a složku `licenses`. MidrySC je nezávislý projekt, RSI ani CIG ho neschvalují ani nepodporují.

## Sestavení přes GitHub (bez instalace čehokoli na PC)
1. Na github.com založ nový repozitář (třeba `hauling-pyro`).
2. Nahraj do něj **obsah** této složky včetně skryté složky `.github` (Add file → Upload files, nebo přes GitHub Desktop).
3. Otevři záložku **Actions**. Sestavení „Sestavení pro Windows“ se spustí samo po nahrání do větve `main` a trvá asi 10–15 minut.
4. Po dokončení otevři běh sestavení a dole v části **Artifacts** stáhni `hauling-pyro-windows` (zip s instalátorem `.exe` a `.msi`).

### Vydání pro ostatní
Vytvoř v repozitáři **Release** se značkou začínající `v` (např. `v1.0.0`). Sestavení pak instalátory samo přiloží k vydání na stránce *Releases* a odtud si je může stáhnout kdokoli.
Novou verzi vydáš tak, že změníš číslo verze v `src-tauri/tauri.conf.json` a `src-tauri/Cargo.toml` a vytvoříš nový Release (např. `v1.0.1`).

## Automatické aktualizace (od verze 1.2.0)
Aplikace při každém spuštění zkontroluje, jestli na stránce *Releases* není novější verze. Pokud ano, nabídne **Aktualizovat a restartovat**. Ručně jde kontrolu spustit v Nastavení.

Podmínky:
1. Repozitář musí být **veřejný** (aplikace stahuje aktualizace bez přihlášení).
2. V repozitáři musí být secret **`TAURI_SIGNING_PRIVATE_KEY`** s obsahem soukromého klíče (Settings → Secrets and variables → Actions → New repository secret). Klíč nemá heslo. Veřejný klíč je v `src-tauri/tauri.conf.json`.
3. Novou verzi vydáš tak, že zvýšíš číslo verze (`src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `package.json`), nahraješ změnu a vytvoříš Release se značkou `MidrySC_X.Y.Z` (dříve `Hauling_Pyro_X.Y.Z`, funguje i `vX.Y.Z`). Sestavení k vydání přiloží instalátor, jeho podpis (`.sig`) a `latest.json`, ze kterého si aplikace aktualizaci najde.

Soukromý klíč pečlivě uschovej. Při jeho ztrátě už nepůjde vydat aktualizaci, kterou by stávající instalace přijaly, a všichni by museli novou verzi nainstalovat ručně. Bez secretu se aplikace sestaví také, jen bez podepsaných aktualizací.

## Instalace a první spuštění
- Spusť `MidrySC_X.Y.Z_x64-setup.exe` (doporučeno), případně `.msi`.
- Windows SmartScreen může ukázat „Systém Windows ochránil počítač“, protože instalátor není podepsaný certifikátem. Klikni na **Další informace → Přesto spustit**.
- Aplikace potřebuje Microsoft WebView2 (ve Windows 10/11 bývá). Pokud chybí, instalátor ho stáhne sám.

## Úpravy aplikace
Celá aplikace je v jednom souboru `src/index.html`. Po úpravě stačí nahrát změnu na GitHub a sestavení proběhne znovu.

Lokální vývoj (volitelné): nainstaluj Node.js, Rust (rustup.rs) a `protoc` (Protocol Buffers, potřebuje ho Star Citizen SDK) a spusť `npm install` a pak `npm run dev`.

## Struktura
```
src/index.html                     aplikace (HTML + JS)
src-tauri/src/lib.rs               ukládání souboru, záloha, okno navrchu, příkazy telemetrie
src-tauri/src/telemetry.rs         připojení k telemetrii hry (Star Citizen SDK), jen čtení
licenses/                          licence Star Citizen SDK (instalují se s aplikací)
src-tauri/tauri.conf.json          název, okno, instalátor
src-tauri/icons/                   ikony
.github/workflows/build-windows.yml  automatické sestavení
```
