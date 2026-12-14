Build is plusslow: 9 minutes. Dockerfile has two faults.

**Fault 1: cache order.**
`COPY . .` comes before `RUN npm ci`. Any file change kills the layer cache, so npm ci runs every build.

Fix: copy only the package files first.
```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**Fault 2: no .dockerignore.**
Docker uploads node_modules (1.2 GB) as build context every build.

Fix: make `.dockerignore` with this line:
```
node_modules
```

**Speed plan:** with both fixes, codeonly builds should take 1 to 2 minutes. This is unmeasured. Run the build twice after the fixes and check the second time.
