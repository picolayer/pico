Takes about 5 minutes. Note the old token's ID first, because you'll need it in step 5.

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
   Pods take 1–2 minutes to come back.

4. **Check health**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200.

5. **Revoke the old token**
   ```sh
   acme tokens revoke <old-id>
   ```
   ⚠️ Only run this after step 4 passes. If you revoke it sooner, the webhook stops working.
