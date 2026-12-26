// Serves the built app against a throwaway SQLite database, isolated from the local environment.
import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, rmSync, symlinkSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const binary = join(root, 'target/debug/laravel-rust-task-app');
const work = join(root, 'target/e2e');

// The app reads `.env` from its working directory, so it runs from one that has none.
// Leaving out `public/hot` also keeps it on the built assets while `npm run dev` is running.
const base = join(work, 'app');
mkdirSync(join(base, 'public'), { recursive: true });
mkdirSync(join(base, 'storage/logs'), { recursive: true });
if (!existsSync(join(root, 'public/build/manifest.json')) || !existsSync(binary)) {
    console.error('The app is not built. Run `npm run test:e2e`, which builds it first.');
    process.exit(1);
}

// Recreated every run, so a link left over from a moved checkout cannot break it.
for (const path of ['resources', 'public/build']) {
    rmSync(join(base, path), { force: true });
    symlinkSync(join(root, path), join(base, path));
}

// Nothing is inherited from the parent: a stray DATABASE_URL must never reach `migrate:fresh`.
const env = {
    APP_BASE_PATH: base,
    APP_ENV: 'local',
    APP_KEY: `base64:${randomBytes(32).toString('base64')}`,
    APP_URL: 'http://127.0.0.1:8100',
    SERVER_PORT: '8100',
    DB_CONNECTION: 'sqlite',
    DATABASE_URL: `sqlite://${join(work, 'database.sqlite')}?mode=rwc`,
    BCRYPT_ROUNDS: '4',
    CACHE_STORE: 'memory',
    INERTIA_SSR: 'false',
    LOG_LEVEL: 'warn',
    MAIL_MAILER: 'log',
    QUEUE_CONNECTION: 'sync',
    SESSION_DRIVER: 'memory',
    // A closed port: the weather lookup fails at once instead of calling the real API.
    HTTPS_PROXY: 'http://127.0.0.1:9',
};

const migration = spawnSync(binary, ['migrate:fresh'], { cwd: base, env, stdio: 'inherit' });
if (migration.status !== 0) {
    if (migration.error) {
        console.error(migration.error);
    }
    process.exit(migration.status ?? 1);
}

spawn(binary, [], { cwd: base, env, stdio: 'inherit' }).on('exit', (code) => process.exit(code ?? 1));
