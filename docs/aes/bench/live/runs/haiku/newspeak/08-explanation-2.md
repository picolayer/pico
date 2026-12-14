Build is plusslow for two cause.

One: Dockerfile do `COPY . .` before `RUN npm ci`. Any file change break cache. So npm ci run every build. Doubleplus waste.

Fix: put package files first:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Two: no `.dockerignore`. So Docker send node_modules, 1.2 gigabyte, as build context every build. Fix: make file `.dockerignore` with one line:

```
node_modules
```

With both fix, code-only build should take one to two minute. Not yet measured. Run build again to check.
