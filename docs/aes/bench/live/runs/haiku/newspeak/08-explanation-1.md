Build is slow because of two ungood things.

1. Dockerfile do `COPY . .` before `RUN npm ci`. Any file change break cache. So npm ci run every build, and it is slow.

Fix: copy only package files first, then install, then copy rest:
```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

2. No .dockerignore. So Docker send node_modules (1.2 GB) as build context every build.

Fix: make file .dockerignore with this line:
```
node_modules
```

With both fixes, code-only build should take 1 to 2 minute. Not yet tested.
