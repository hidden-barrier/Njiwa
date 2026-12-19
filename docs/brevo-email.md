# Luxeora production email with Brevo

Luxeora sends signup verification and password-reset links using Brevo's SMTP relay through `lettre`. Configure the values below in the API deployment environment or secret manager; do not commit real SMTP credentials or put them in the web client.

## Brevo account setup

1. Enable transactional email in Brevo.
2. Authenticate the sending domain in Brevo. Publish its required SPF and DKIM DNS records, and configure DMARC for the domain.
3. Add and verify the sender address used by Luxeora.
4. Create an SMTP key. Use the Brevo SMTP login as `SMTP_USERNAME` and the SMTP key as `SMTP_PASSWORD`; an API key is not an SMTP password.

## API environment

Set these variables for the API process, substituting your real site and sender domains:

```dotenv
SITE_ORIGIN=https://shop.example.com
SMTP_HOST=smtp-relay.brevo.com
SMTP_PORT=587
SMTP_USE_STARTTLS=true
SMTP_USERNAME=<brevo-smtp-login>
SMTP_PASSWORD=<brevo-smtp-key>
SMTP_FROM="Luxeora <no-reply@example.com>"
```

`SITE_ORIGIN` must be the exact HTTPS origin of the web app, without a path. It is also used for CORS. `SMTP_FROM` must be a sender address verified in Brevo. Keep the SMTP key in the deployment's secret store and restrict access to the API service.

Release builds validate these settings at startup and refuse to start if required values are missing, the origin/sender/host/port is malformed, or STARTTLS is disabled. Brevo verifies the SMTP login and key when the first message is sent, so a successful real signup/reset delivery is still required to confirm credentials and sender/domain configuration. Port 587 with STARTTLS is the recommended setup. Plaintext SMTP is restricted to development builds for local Mailpit use.

## Verify delivery

After deploying the API and web client:

1. Register with an address you control and follow the verification link.
2. Request a password reset for that account and follow the reset link.
3. Check Brevo's transactional email logs and the recipient inbox/spam folder if either message is delayed or rejected.

The verification link expires after 24 hours; password-reset links expire after 30 minutes. Never paste SMTP credentials into logs, tickets, or chat.
