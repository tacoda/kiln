# kiln

A free, self-hosted git forge with a build system. You get repositories you push
to over git's smart HTTP protocol, issues, pull requests, and builds that run
your commands in parallel and stream their logs to your browser. It's built on
[Laravel for Rust](https://laravel.com/rust/docs), it's MIT licensed, and it
costs nothing to run: on your laptop, in Docker, on a VM, or on a VPS.

If GitHub goes down (or you want out), kiln keeps working, and you can sync your
repositories to GitHub or GitLab later.

## What works

- **Repositories** with git smart HTTP: clone, fetch, and push to
  `http://your-host:8000/git/{id}`
- **Issues** with comments, and open/close state
- **Pull requests**: file one from a branch, merge it, and kiln pushes the
  merge commit and starts a build
- **Builds**: each push starts a durable workflow that clones your repository
  and runs the commands you configure, in parallel. Logs stream live into the
  build page over WebSockets. Failed builds email the repository owner and
  retry steps with backoff, so a flaky mirror or runner recovers on its own.
- **Mirrors** (optional): push your repository to GitHub or GitLab, on every
  sync schedule or after an outage, with the access token stored encrypted

## Run it in Docker

The compose file wires up Postgres, the web server, a queue worker, the
scheduler, and the WebSocket server. Everything kiln stores lives in named
volumes (`postgres-data` and `kiln-storage`), so restarts and upgrades keep
your repositories, builds, and data.

```shell
export APP_KEY=$(docker compose run --rm migrate key:generate --show)
docker compose up -d --build
```

Then open http://localhost:8000 and sign in with GitHub (set
`GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` in `.env` for local use, or see
the compose file for the container environment).

## Run it locally for development

You need Rust 1.99+ (`rustup update stable`), Node.js, and Postgres running
locally. Point `DATABASE_URL` in `.env` at your database, then:

```shell
laravel migrate
npm install
npm run dev
```

That starts the web server, a queue worker, and Vite together. In another
terminal, run the WebSocket server for live logs:

```shell
laravel reverb:start
```

## Run the tests

The tests build real repositories with git and fake the build commands, so the
suite needs a local `git` and Postgres. The tests share one filesystem, so run
them serially:

```shell
cargo test -- --test-threads=1
```

## Honest limits

This is a working core, not a GitHub replacement:

- Git endpoints run without authentication; put a reverse proxy in front if
  you expose kiln beyond localhost.
- Mirror sync stores the forge token in the clone URL for `git push`, which
  shows up in the machine's process list. A credential helper is the next step.
- Pull requests merge with `git merge --no-ff`; there's no diff view or merge
  conflict resolution UI (a conflicting merge fails with a 409).

## License

[MIT](LICENSE.md).
