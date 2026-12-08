Tokenrotate stagehook: fiveminute work.

1. Newtoken make:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Newtoken store:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Hook restart:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods return onetwo minutes.

4. Hook check:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   Answer must 200.

5. Oldtoken unmake:
   ```
   acme tokens revoke <old-id>
   ```
   Only after step 4 good. Step 5 before step 4 good: hook dead. Doubleplusungood.
