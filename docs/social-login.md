# Social login (Google i GitHub)

Prijava i registracija preko Google i GitHub računa, s ugrađenim `laravel::auth::social` modulom Laravel Rusta.

## Kako radi

- Gumbi *Continue with Google* / *Continue with GitHub* su na `/login` i `/register`, iznad obrasca.
- Gumb se prikaže **samo ako su u `.env` upisani i client ID i client secret** tog providera.
- Novi korisnik dobije ulogu `user` i zapis "Registered with google/github" u activity logu.
- Postojeći račun (registriran lozinkom) poveže se s providerom **samo ako provider potvrdi e-mail adresu**. Ako račun nikad nije potvrdio e-mail, njegova lozinka se briše (zaštita od preuzimanja računa).
- Korisnik s uključenim 2FA nakon providera ide na `/two-factor-challenge`, ne preskače 2FA.
- Korisnik koji je otkazao prijavu kod providera vraća se na `/login`.
- Korisnik registriran preko providera nema lozinku. Za prijavu formom ili uključivanje 2FA (traži potvrdu lozinke) prvo je postavi preko *Forgot password?*.

## Povratne (redirect) adrese

Aplikacija šalje povratnu adresu prema adresi s koje je otvorena, zato kod providera registriraj **obje**:

```
http://localhost:8000/auth/google/callback
http://127.0.0.1:8000/auth/google/callback

http://localhost:8000/auth/github/callback
http://127.0.0.1:8000/auth/github/callback
```

Za produkciju dodaj i `https://tvoja-domena/auth/google/callback` i `https://tvoja-domena/auth/github/callback`.

## GitHub

1. https://github.com/settings/developers → **OAuth Apps → New OAuth App**.
2. **Application name:** `Laravel Rust Starter (local)`, **Homepage URL:** `http://localhost:8000`.
3. Pod **Redirect URIs** upiši obje GitHub adrese iz gornjeg popisa (**Add redirect URI**, do 10 adresa).
4. *Allow wildcard matching* i *Enable Device Flow* ostavi isključeno.
5. **Register application** → kopiraj **Client ID** → **Generate a new client secret** i odmah kopiraj secret (prikaže se samo jednom).

## Google

1. https://console.cloud.google.com → gore lijevo odaberi ili napravi projekt (preporuka: poseban projekt, npr. `laravel-rust-starter`, jer se ime consent screena prikazuje korisnicima).
2. **☰ → APIs & Services → OAuth consent screen** (otvara *Google Auth Platform*) → **Get started**:
   - **App name:** `Laravel Rust Starter`, **User support email:** tvoj e-mail
   - **Audience:** *External*
   - **Contact information:** tvoj e-mail → suglasnost → **Create**
3. **Audience → Test users → Add users**: dodaj Gmail adrese koje smiju testirati. Dok je aplikacija u načinu *Testing*, prijaviti se mogu samo one.
4. **Clients → Create client**:
   - **Application type:** Web application
   - **Authorized JavaScript origins:** prazno
   - **Authorized redirect URIs:** obje Google adrese iz gornjeg popisa
5. **Create** → kopiraj **Client ID** i **Client secret** (secret se kasnije više ne može vidjeti; *Download JSON* ako ga želiš spremiti).

Promjene na Google klijentu mogu trebati od 5 minuta do nekoliko sati da počnu vrijediti.

## `.env`

```
GOOGLE_CLIENT_ID=...apps.googleusercontent.com
GOOGLE_CLIENT_SECRET=GOCSPX-...

GITHUB_CLIENT_ID=...
GITHUB_CLIENT_SECRET=...
```

`laravel dev` prati `.env` i sam se restarta; osvježi `/login` i gumbi su tu. `.env` je u `.gitignore`, ključevi ne idu u repo.

## Česti problemi

| Simptom | Uzrok i rješenje |
|---|---|
| Gumb se ne prikazuje | Nedostaje client ID ili secret u `.env`. |
| `404` na `/auth/{provider}/redirect` | Isto: nedostaje ID ili secret (terminal javlja `set ..._CLIENT_ID and ..._CLIENT_SECRET`). |
| GitHub: *The redirect_uri is not associated with this application* | Adresa s koje si otvorio aplikaciju (`localhost` ili `127.0.0.1`) nije registrirana na GitHubu. Dodaj obje. |
| Google: `redirect_uri_mismatch` | Isto za Google; adresa mora biti točno ista, bez `/` na kraju. Ili pričekaj da se promjena primijeni. |
| Google: `access_denied` / *app has not completed verification* | Tvoj Gmail nije u **Audience → Test users**. |
| `403` nakon povratka s providera | Sesija ne odgovara (npr. stari callback URL ili prijava započeta na drugoj adresi). Kreni ponovno s `/login`. |
| Google Cloud ne da napraviti projekt | Kvota projekata. Obriši nekorištene u **IAM & Admin → Manage resources** (https://console.cloud.google.com/cloud-resource-manager); obrisani se broje u kvotu još 30 dana. Projekt se stvara desetak sekundi, ne klikaj *Create* dvaput. |

## Produkcija

- Dodaj produkcijske callback adrese kod oba providera i postavi `APP_URL` na pravu domenu (HTTPS).
- Generiraj nove secrete umjesto lokalnih.
- Google: u **Audience** klikni *Publish app* da se mogu prijaviti svi, ne samo test korisnici (za osnovne podatke, ime i e-mail, verifikacija nije potrebna).

## Gdje je kod

| Što | Datoteka |
|---|---|
| Rute | `src/routes/web.rs` |
| Redirect i callback, povezivanje računa, 2FA | `src/http/handlers/social.rs` |
| Koji su provideri uključeni | `src/config/services.rs` (`SocialLogin`) |
| Migracija (`provider`, `provider_id`, nullable `password`) | `database/migrations/2026_12_13_000000_add_social_login_to_users_table.rs` |
| Gumbi | `resources/js/components/SocialLogin.tsx` |
| Testovi | `tests/social_login.rs` |
