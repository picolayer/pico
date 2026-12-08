Rotation takes about 5 minutes. Before you start, note the ID of the current token, because you'll need it in the last step.

1. **Create the new token:**
   ```
   acme tokens create --env staging --name webhook
   ```

2. **Store it in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook so it picks up the new secret:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1–2 minutes to come back.

4. **Check that it's healthy:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   ⚠️ Only do this after step 4 passes. If you revoke it earlier, the webhook stops working.
