Rotating the staging webhook token takes about 5 minutes. Follow these steps in order.

1. Create a new token:

   ```
   acme tokens create --env staging --name webhook
   ```

   Copy the token that the command prints, and note the ID of the old token for step 5.

2. Store the new token in Secrets Manager:

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment so the pods load the new token:

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to come back.

4. After the pods restart, check the health endpoint:

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

   The command should return HTTP 200.

5. Revoke the old token:

   ```
   acme tokens revoke <old-id>
   ```

   Revoke the old token only after step 4 passes. If you revoke it earlier, the webhook stops working.
