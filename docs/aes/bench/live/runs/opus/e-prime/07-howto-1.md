The whole rotation takes about 5 minutes:

1. **Create a new token:**
   ```sh
   acme tokens create --env staging --name webhook
   ```
   Note the new token value and the ID of the old token, since step 5 needs it.

2. **Store the new token in Secrets Manager:**
   ```sh
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook deployment** so it picks up the new secret:
   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Check the health endpoint:**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   You need a 200 response before you continue.

5. **Revoke the old token:**
   ```sh
   acme tokens revoke <old-id>
   ```
   ⚠️ Run this only after step 4 passes. If you revoke the old token first, the webhook stops working.
