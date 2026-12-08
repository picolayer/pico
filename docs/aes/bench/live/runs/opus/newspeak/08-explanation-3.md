Build ninetime minutes. Two ungood things.

**Ungood one: cache unwork.**
Dockerfile makes `COPY . .` before `RUN npm ci`. Any filechange kills layercache. npm ci runs every build.

Goodfix: copy packagefiles first, npm ci, then copy all.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now npm ci runs only when packagefiles change.

**Ungood two: no .dockerignore.**
Docker sends node_modules (1.2 GB) as buildcontext every build. Plusslow.

Goodfix: make `.dockerignore`:

```
node_modules
```

**Result:** Both fixes make codeonly build onetime to twotime minutes. This number is thinkful, unmeasured. Make build, measure.
