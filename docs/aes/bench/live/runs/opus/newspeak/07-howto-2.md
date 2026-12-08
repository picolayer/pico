Tokenrotate stagingwebhook. Timefull: five minutes.

1. Make newtoken:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Store newtoken:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods return in one to two minutes. Wait.

4. Check:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   Must give 200.

5. Revoke oldtoken:
   ```
   acme tokens revoke <old-id>
   ```
   Do step 5 only after step 4 gives 200. Revoke beforewise, webhook unworks.
