Rotating the token takes about 5 minutes. Run these steps in order.

1. Create a new token:

   ```
   acme tokens create --env staging --name webhook
   ```

   Copy the new token from the output. The command prints it once, so save it before you continue.

2. Store the new token in Secrets Manager:

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment so its pods load the new token:

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to come back.

4. Check the health endpoint. It must return HTTP 200:

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

5. Revoke the old token, using its ID in place of `<old-id>`:

   ```
   acme tokens revoke <old-id>
   ```

   Revoke the old token only after step 4 passes. If you revoke it earlier, the webhook stops working.
