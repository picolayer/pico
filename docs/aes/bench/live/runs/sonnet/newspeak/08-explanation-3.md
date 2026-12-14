Build is doubleplusunfast: 9 minutes. Two ungood things cause it.

**1. Cache ungood.**
Dockerfile has `COPY . .` before `RUN npm ci`. Any file change kills cache layer. So npm ci runs every build.

Fix: copy lockfiles first.
```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**2. Context ungood.**
No .dockerignore. Docker uploads node_modules (1.2 GB) every build.

Fix: make .dockerignore with this line:
```
node_modules
```

**Result:** with both fixes, codeonly builds should take 1 to 2 minutes. This is unmeasured, only thinked. Run build and measure.
