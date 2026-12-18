export interface GameWallEntry {
  id: string;
  title: string;
  store: 'Steam' | 'Epic' | 'GOG';
  appId: string;
  status: 'VerifiedFree' | 'Owned' | 'DLC Eligible';
  recordedDate: string;
  sizeLabel: string;
}

export const GITHUB_REPO_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault';
export const GITHUB_RELEASES_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/releases';
export const GITHUB_ISSUES_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/issues';
export const GITHUB_SECURITY_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/blob/main/SECURITY.md';
export const GITHUB_LICENSE_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/blob/main/LICENSE';
export const GITHUB_ARCH_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/blob/main/docs/ARCHITECTURE.md';

export const GAME_WALL_PREVIEW: GameWallEntry[] = [
  {
    id: 'entry-1',
    title: 'Half-Life 2',
    store: 'Steam',
    appId: 'AppID 220',
    status: 'VerifiedFree',
    recordedDate: '2024-11-16',
    sizeLabel: '6.5 GB',
  },
  {
    id: 'entry-2',
    title: 'Control',
    store: 'Epic',
    appId: 'Epic Catalog',
    status: 'Owned',
    recordedDate: '2024-12-25',
    sizeLabel: '42.0 GB',
  },
  {
    id: 'entry-3',
    title: 'Metro: Last Light Redux',
    store: 'GOG',
    appId: 'GOG DRM-Free',
    status: 'Owned',
    recordedDate: '2025-01-09',
    sizeLabel: '9.8 GB',
  },
  {
    id: 'entry-4',
    title: 'Portal 2 Soundtrack DLC',
    store: 'Steam',
    appId: 'AppID 323180',
    status: 'DLC Eligible',
    recordedDate: '2025-02-04',
    sizeLabel: '0.6 GB',
  },
  {
    id: 'entry-5',
    title: 'Dredge',
    store: 'Epic',
    appId: 'Epic Catalog',
    status: 'VerifiedFree',
    recordedDate: '2025-03-14',
    sizeLabel: '1.4 GB',
  },
  {
    id: 'entry-6',
    title: 'System Shock 2',
    store: 'GOG',
    appId: 'GOG DRM-Free',
    status: 'Owned',
    recordedDate: '2025-04-02',
    sizeLabel: '0.9 GB',
  },
];

export const SOURCE_BUILD_COMMANDS = `git clone https://github.com/mertgoevse-wq/SteamFreeVault.git
cd SteamFreeVault

# Build and run the headless CLI
cargo build --release -p steamfreevault --bin aurora
./target/release/aurora --help

# Build and launch the Tauri v2 desktop app
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build`;
