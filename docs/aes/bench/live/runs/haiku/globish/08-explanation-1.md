Your build takes 9 minutes mainly because of two problems in your setup.

**Problem 1: The Dockerfile copies all files before installing packages.**

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker saves each step as a cache, which is a stored copy of earlier results. When any file changes, Docker must repeat that step and every step after it. So `npm ci` runs again on every build, even when you only changed your code.

Fix: copy only the package files first, install, then copy the rest:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when `package.json` or `package-lock.json` changes.

**Problem 2: You have no .dockerignore file.**

Before each build, Docker sends your project folder to the builder. Your `node_modules` folder is 1.2 GB, so Docker sends it every time. This is slow, and the image gets files it does not need.

Fix: create a file named `.dockerignore` in the project root with this line:

```
node_modules
```

**Expected result:** After both changes, builds that only change code should take 1 to 2 minutes. I have not measured this. Please run a build to confirm.

**Note:** The first build after these changes will still take a full 9 minutes. Docker has no saved steps yet. Later builds will be faster.

Do you want me to apply these two changes to your Dockerfile and create the `.dockerignore` file?
