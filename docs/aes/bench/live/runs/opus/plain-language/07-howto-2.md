Rotating the staging webhook token takes about 5 minutes. **Do not revoke the old token until the health check in step 4 passes.** If you revoke it early, the webhook stops working.

## Steps

1. **Create a new token.**
   ```sh
   acme tokens create --env staging --name webhook
   ```
   Copy the new token from the output.

2. **Store the new token in AWS Secrets Manager.**
   ```sh
   aws secretsmanager put-secret-value \
     --secret-id staging/webhook-token \
     --secret-string <new-token>
   ```

3. **Restart the webhook so it picks up the new token.**
   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back. Wait for them before you go on.

4. **Check that the webhook works.**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200. If it fails, stop here. The old token is still active, so nothing is broken yet.

5. **Revoke the old token.**
   ```sh
   acme tokens revoke <old-id>
   ```
   Replace `<old-id>` with the ID of the old token, not the new one.
