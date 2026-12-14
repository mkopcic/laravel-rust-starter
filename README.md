# Laravel Rust starter kit

Vlastiti starter kit na Laravel Rustu 0.3 (beta): auth, uloge, activity log i health provjere, s Inertia + React frontendom.

## Što je unutra

| Dio | Paket | Verzija |
|---|---|---|
| Framework | `laravel-rust` | 0.3 |
| Auth | `laravel-fortify` (rivervo, community port) | 0.5.0 |
| Uloge i dozvole | `spatie-laravel-permission` | 0.1.5 |
| Activity log | `spatie-laravel-activitylog` | 0.2.5 |
| Health | `spatie-laravel-health` | 0.1.7 |
| Frontend | Inertia + React + Flux for React (iz službenog `laravel-rust-flux-react` kita) | |

### Funkcionalnosti

- **Auth (Fortify):** login, logout, registracija, zaboravljena lozinka i reset, promjena profila, promjena lozinke, potvrda lozinke, dvofaktorska autentikacija (TOTP s QR kodom, recovery kodovi).
- **Social login (Google, GitHub):** ugrađeni `laravel::auth::social`. Gumbi *Continue with ...* na Login i Register stranici pojave se samo za providere s client ID-em i secretom u `.env` (upute: [docs/social-login.md](docs/social-login.md)). Korisnik s uključenim 2FA i dalje mora proći 2FA korak. Postojeći račun se poveže samo ako provider potvrdi e-mail adresu.
- **Uloge:** `admin` i `user`. Novi korisnik pri registraciji dobije ulogu `user`.
- **Welcome stranica:** gost vidi *Log in* i *Register*, ulogirani korisnik vidi svoje ime, *Log out* i *Dashboard*.
- **Admin dio** (samo uloga `admin`): `/admin/activity` (zadnjih 50 zapisa activity loga) i `/admin/health` (Spatie Health dashboard s gumbom *Run checks now*).
- **Activity log:** bilježi registraciju, promjenu profila, promjenu lozinke i reset lozinke (log `auth`).
- **Health provjere:** baza, zauzeće diska, debug mode, okruženje (`production`). `health:check` se pokreće iz schedulera svake minute; ručno iz konzole (`laravel health:check`) ili gumbom *Run checks now* na `/admin/health` (otvara `/admin/health?fresh`).
- **Iza proxyja:** `trust_proxies(["127.0.0.1"])` za rad iza nginxa/Apachea na istom serveru.

### Google i GitHub prijava

Postavljanje (GitHub OAuth App, Google Cloud), `.env` ključevi i česti problemi: [docs/social-login.md](docs/social-login.md).

Email verifikacija i passkeys su isključeni (trebaju mail i JS klijent). Uključuju se u `src/app.rs` (`fortify.features`).

## Pokretanje (Windows, PowerShell)

Treba: Rust 1.99+, Node.js, PostgreSQL (npr. Laragon), Laravel CLI.

```powershell
cd E:\RUST\laravel-rust-starter
copy .env.example .env
# u .env postavi DATABASE_URL, npr. postgres://postgres@127.0.0.1:5432/laravel_rust_starter
laravel key:generate
npm install
laravel migrate
laravel db:seed
laravel dev
```

Aplikacija je na http://127.0.0.1:8000.

### Testni korisnici (iz seedera)

| Email | Lozinka | Uloga |
|---|---|---|
| admin@example.com | password | admin |
| test@example.com | password | user |

Promijeni ih prije bilo kakve upotrebe izvan lokalnog razvoja (`database/seeders/mod.rs`).

## Testovi

Testovi koriste zasebnu bazu. Napravi `.env.testing`:

```env
DATABASE_URL=postgres://postgres@127.0.0.1:5432/laravel_rust_starter_test
```

```powershell
cargo test
```

## Gdje je što

| Što | Datoteka |
|---|---|
| Registracija providera, Fortify značajke, scheduler | `src/app.rs` |
| Fortify: Inertia stranice, rate limiteri, preusmjeravanja | `src/providers/fortify.rs` |
| Fortify akcije (registracija, profil, lozinka, reset) | `src/actions/fortify/` |
| Activity log helper | `src/actions/activity.rs` |
| Health provjere | `src/providers/health.rs` |
| Health dashboard (override Spatie predloška, gumb za pokretanje) | `resources/views/vendor/health/dashboard.html` |
| Welcome stranica | `resources/js/pages/Welcome.tsx` |
| Rute (dashboard, settings, admin, social login) | `src/routes/web.rs` |
| Social login (redirect, callback, povezivanje računa) | `src/http/handlers/social.rs` |
| Koji su provideri uključeni | `src/config/services.rs` (`SocialLogin`) |
| Model korisnika (2FA kolone) | `src/models/user.rs` |
| Migracija za Spatie Permission | `database/migrations/2026_12_12_000000_create_permission_tables.rs` |
| Seeder (uloge, korisnici) | `database/seeders/mod.rs` |
| Auth stranice | `resources/js/pages/auth/` |
| Gumbi *Continue with ...* | `resources/js/components/SocialLogin.tsx` |
| Postavke (profil, lozinka, 2FA) | `resources/js/pages/settings/Index.tsx` |
| Admin activity log | `resources/js/pages/admin/Activity.tsx` |
| Testovi | `tests/` |

Migracije za Fortify (2FA kolone), Activitylog i Health registriraju sami paketi.

## Deployment

Upute za deployment (CWP Pro i Virtualmin, više aplikacija po korisniku) još nisu u repou.

## Napomene

- Sve je beta (0.x). Spatie portovi i Fortify port nisu stabilni, API se može mijenjati.
- Prije nadogradnje Laravel Rusta provjeri da svi paketi podržavaju novu verziju.
- Fortify je community port (rivervo), nije službeni Laravel paket.
