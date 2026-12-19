# Software třetích stran

## Star Citizen SDK (Cloud Imperium Games / Roberts Space Industries)

Desktopová aplikace používá k připojení k telemetrii hry crates `sc-telemetry-client` a `sc-telemetry-proto`
ze Star Citizen SDK (https://github.com/cig-oss/starcitizen-sdk, značka `sc-5.0.4`, bez úprav).

- Licence: *Star Citizen Developer Terms and Licence* – `licenses/StarCitizen-SDK-LICENSE.txt`,
  oznámení `licenses/StarCitizen-SDK-NOTICE.txt`. Oba soubory se instalují s aplikací (složka `licenses`).
- Hauling Pyro je nezávislý fanouškovský projekt. Není oficiální a Roberts Space Industries ani
  Cloud Imperium Games ho neschvalují ani nepodporují.
- Nástroj je a zůstane zdarma, bez reklam a placených funkcí.
- Hauling Pyro telemetrii jen čte. Funkci `TriggerGameAction` nepoužívá a nic ve hře neovládá ani neautomatizuje.

Ostatní závislosti (Tauri, tokio, tonic, prost, keyring…) jsou pod licencemi MIT / Apache-2.0, viz `src-tauri/Cargo.lock`.
