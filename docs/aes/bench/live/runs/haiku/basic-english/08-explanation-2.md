There are two main reasons.

**1. The COPY line runs too early.** Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker saves each step as a cache layer and uses it again when nothing has changed. When any file in the project changes, the cache from `COPY . .` is no longer valid. Every step after it runs again, including `npm ci`, which takes most of the 9 minutes.

Copy only the package files first, run `npm ci`, and then copy the rest:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when the package files change.

**2. There is no .dockerignore file.** Before each build, Docker sends the whole project to the builder. Your `node_modules` folder is about 1.2 GB, so it is sent every time, even though the image installs its own copy. Create a file named `.dockerignore` in the project root with this line:

```
node_modules
```

With both changes, builds that only change your code should take about 1 to 2 minutes. I have not tested this, so please check the time after your next build.

Shall I make these two changes to the Dockerfile and add the .dockerignore file?
