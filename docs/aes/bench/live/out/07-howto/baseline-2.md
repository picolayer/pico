About 5 minutes. Note the old token's ID first, because you need it in step 5.

1. **Create the new token**
   ```sh
   acme tokens create --env staging --name webhook
   ```

2. **Store it**
   ```sh
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook**
   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1–2 minutes to come back.

4. **Check health.** It must return 200.
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```

5. **Revoke the old token**
   ```sh
   acme tokens revoke <old-id>
   ```
   ⚠️ Do this only after step 4 passes. If you revoke it earlier, the webhook stops working.
