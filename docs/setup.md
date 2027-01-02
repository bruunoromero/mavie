# Setup guide

This puts Mavie online and on your iPhone. You do it once. Everything is free.

- **Time:** about 45 minutes. You can stop after any part and come back.
- **Use a computer** for parts 1 to 4, and the iPhone for part 5.
- **No terminal needed.**

You will collect six values and save each one in GitHub right away:

- [ ] `CLOUDFLARE_ACCOUNT_ID` (part 1)
- [ ] `CLOUDFLARE_API_TOKEN` (part 1)
- [ ] `GOOGLE_CLIENT_ID` (part 2)
- [ ] `GOOGLE_CLIENT_SECRET` (part 2)
- [ ] `HOST_EMAIL` (part 3)
- [ ] `SESSION_SECRET` (part 3)

> Cloudflare and Google rename buttons now and then. If a name here doesn't match, pick the closest one.

> Never paste these values into a chat, an issue or a file in this repository. They go only in GitHub's secrets page.

## How to save a value

You will do this six times. Keep this page open in its own tab:

**<https://github.com/bruunoromero/mavie/settings/secrets/actions>**

1. Click **New repository secret**.
2. In **Name**, paste the name from this guide.
3. In **Secret**, paste the value.
4. Click **Add secret**.

You should see the name in the list. GitHub never shows the value again. That is normal.

---

## Part 1: Cloudflare

Cloudflare runs the app.

### 1A. Create the account

1. Open <https://dash.cloudflare.com/sign-up>.
2. Sign up. If it asks for a plan, choose **Free**.
3. Open the email Cloudflare sends you and click the link to verify your address.

If it asks you to add a website or domain, skip it. You don't need one.

### 1B. Create an empty app called `mavie`

This reserves the app's address. The real app replaces it later.

1. Open [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages).
2. Click **Create application** (or **Create**).
3. Choose the simplest starter, **Hello World**. Don't connect a Git repository.
4. Change the name to exactly:
   ```
   mavie
   ```
5. Click **Deploy**.

You should see that `mavie` was deployed, with an address like `https://mavie.something.workers.dev`.

6. Click the address. You should see a short text such as "Hello World".
7. Copy the address into a note. It is not secret. You need it in part 2.

### 1C. Save the account ID

1. Go back to [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages).
2. Find **Account ID**, under **Account details**.
3. Click the copy button next to it. It is 32 letters and digits.
4. [Save it](#how-to-save-a-value) in GitHub with this name:
   ```
   CLOUDFLARE_ACCOUNT_ID
   ```

Can't find it? Press `Cmd + K` (`Ctrl + K` on Windows), type `Copy account ID` and choose that result.

### 1D. Save the token

The token lets GitHub update `mavie`, and nothing else in your account.

1. Open [Account API tokens](https://dash.cloudflare.com/?to=/:account/settings/api-tokens).
2. Click **Create token**.
3. Name it `mavie deploy`.
4. Choose **Start from scratch**.
5. For the scope, choose **Specified Workers**, then select **mavie**.
6. Under **Individual Workers**, choose **Editor**.
7. Leave the expiration at **No expiration**.
8. Click **Review token**. You should see only `mavie`, with **Editor**.
9. Click **Create token**.
10. Copy the token now. Cloudflare shows it only once.
11. [Save it](#how-to-save-a-value) in GitHub with this name:
    ```
    CLOUDFLARE_API_TOKEN
    ```

### 1E. Turn on Analytics Engine

Mavie counts there how it is used, without names. It is free. Do this **before** a version of Mavie with it goes online: until then, Cloudflare may refuse the whole deployment.

1. Open [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages). `mavie` must be in the list already.
2. Find **Analytics Engine**. It may be on that page, or in the menu on the left under **Workers** or **Storage & databases**. You can also press `Cmd + K` (`Ctrl + K` on Windows) and type `Analytics Engine`.
3. If there is a button such as **Set up** or **Enable**, click it.
4. If it offers to create a dataset, you don't need to. Mavie makes its own, `mavie_usage`, with the first event.

If there is nothing to turn on, go on. The first deployment shows whether it works. The token from 1D needs no change: whoever may edit a Worker may also connect it to this.

**Part 1 done.** You should have two secrets in GitHub and the app's address in a note.

---

## Part 2: Google

Google handles the sign-in. Use the Google account you want to sign in to Mavie with.

### 2A. Create a project

1. Open <https://console.cloud.google.com/projectcreate>.
2. Accept the terms if Google asks.
3. In **Project name**, type `Mavie`.
4. Click **Create**.
5. Wait for it to finish, then check that the project picker at the top says **Mavie**. If not, click it and choose **Mavie**.

If Google offers a free trial or asks for a card, skip it. You don't need either.

### 2B. Fill in the sign-in screen

1. Open <https://console.cloud.google.com/auth/overview>.
2. Click **Get started**.
3. **App name:** `Mavie`. **User support email:** yours. Click **Next**.
4. **Audience:** choose **External**. Click **Next**.
5. **Contact information:** your email. Click **Next**.
6. Tick the box to agree, click **Continue**, then **Create**.

### 2C. Allow yourself in

1. Open <https://console.cloud.google.com/auth/audience>.
2. Check that **Publishing status** says **Testing**. Leave it like that for now. You publish the app later, before you [invite somebody](#invite-somebody).
3. Under **Test users**, click **Add users**.
4. Type your Google address and click **Save**.

You should see your address under **Test users**.

Until you publish the app, a page of Google's may stop any other account, before it reaches Mavie's own message.

<details>
<summary>Doesn't "Testing" expire after 7 days?</summary>

Google's approval may expire after 7 days, but Mavie only uses it at the moment you sign in. Mavie then keeps you signed in by itself, for a year after you last used it. If you ever sign in again, Google may just ask you to confirm once more.

</details>

### 2D. Create the sign-in key

1. Open <https://console.cloud.google.com/auth/clients>.
2. Click **Create client**.
3. **Application type:** choose **Web application**.
4. **Name:** `Mavie`.
5. Leave **Authorized JavaScript origins** empty.
6. Under **Authorized redirect URIs**, click **Add URI**.
7. Paste the address from step 1B, with `/api/auth/callback` added at the end. It should look like this, with your own address:
   ```
   https://mavie.something.workers.dev/api/auth/callback
   ```
   Check: it starts with `https://`, there is only one `/` before `api`, and nothing after `callback`.
8. Click **Create**.

You should see a window with a **Client ID** and a **Client secret**. **Keep it open.** Google may not show the secret again.

9. Copy the **Client ID**. It ends in `.apps.googleusercontent.com`. [Save it](#how-to-save-a-value) with this name:
   ```
   GOOGLE_CLIENT_ID
   ```
10. Copy the **Client secret**. [Save it](#how-to-save-a-value) with this name:
    ```
    GOOGLE_CLIENT_SECRET
    ```
11. Close the window.

**Part 2 done.** You should have four secrets in GitHub.

---

## Part 3: Two more values

### 3A. Your address

1. [Save](#how-to-save-a-value) the Google address from step 2C with this name:
   ```
   HOST_EMAIL
   ```

Write it as Google shows it. This account can always sign in. Any other needs an Invitation, which you make in the app (see [Invite somebody](#invite-somebody)).

### 3B. A random password

You never have to type or remember this one. Mavie uses it to keep you signed in.

1. Open your password manager's generator, or <https://bitwarden.com/password-generator/>.
2. Set the length to **64**.
3. Copy the result.
4. [Save it](#how-to-save-a-value) with this name:
   ```
   SESSION_SECRET
   ```

**Part 3 done.** You should have all six secrets in GitHub.

---

## Part 4: Put it online

1. Open <https://github.com/bruunoromero/mavie/actions/workflows/ci.yml>.
2. Click **Run workflow**.
3. Leave the branch at **main** and click the green **Run workflow** button.
4. Refresh the page and click the new run at the top.
5. Wait for **deploy** to finish. The first time can take 20 minutes, so go do something else.

You should see **Deployed** at the bottom of the run's page.

- **Not deployed**? The message names the secret to fix. Fix it, then start part 4 again. If it says there is a newer commit, just start part 4 again.
- Don't trust the green tick alone: a run is also green when it was skipped because a secret is missing or there is a newer commit.

6. Open your app's address on the computer. You should see Mavie and the button **Entrar com o Google**. If you still see "Hello World", wait five minutes and reload.

From now on, every change merged to `main` goes online by itself.

---

## Part 5: On the iPhone

1. Open your app's address in **Safari**. Mavie shows the next steps there, and no button to sign in: that comes in step 7, in the app on the Home Screen. In most other browsers of the iPhone Mavie only asks you to open the link in Safari.
2. Tap the **Share** button. If you don't see it, tap **•••** first.
3. Tap **Add to Home Screen**. You may need to scroll down.
4. If there is an **Open as Web App** switch, leave it on.
5. Tap **Add**.
6. Open **Mavie** from the Home Screen. Safari and the app don't share the sign-in.
7. Tap **Entrar com o Google** and choose your account.
8. If Google says it hasn't verified the app, tap **Continue**. The app is yours.

The first time, you should see **Que bom que você chegou!** Mavie says there what is kept and who could reach it.

9. Tap **Vamos lá** and answer the questions that follow. **Usar assim** takes what is already filled in, and everything can be changed later in **Ajustes**.
10. The last one says **Tudo combinado!** Mavie asks there **Posso te chamar na hora certa?** Tap **Permitir notificações**, and allow them when the iPhone asks. Then tap **Bora!** Mavie then points out four things on the home. **Próximo** leads through them, and **Pular** ends that for good.
11. Close the app completely: swipe it away in the app switcher. Open it again. You should still be signed in, and see Mavie, usually on a hill. The picture, the words and the buttons depend on the day, the time and what you told Mavie.
12. Tap the right icon at the top (**Ajustes**). Under **Notificações**, next to **Neste aparelho**, it should say **Ligadas**. If not, the button **Permitir notificações** is there too.

If you went through these questions before, for example because you are adding Mavie again, they don't come back. Then Mavie asks about notifications on the first screen. If they are asleep or you are on Vacation, so that they don't ask, use the button in **Ajustes**.

**Done.** Mavie is on your phone. Now see that the [next push arrives](#see-that-pushes-arrive).

---

## Invite somebody

Use Mavie yourself for a few days first. Once, before the first Invitation, publish the app at Google. Until then, Google lets in only the test users from 2C:

1. Open <https://console.cloud.google.com/auth/branding>. Check that **App name**, **User support email** and the developer's contact at the end are filled in. Leave the logo empty: with one, Google wants to review the app.
2. Fill in these, with your own address from step 1B:
   - **Application home page:** `https://mavie.something.workers.dev/sobre`
   - **Privacy policy link:** `https://mavie.something.workers.dev/privacidade`
   - **Terms of service link:** `https://mavie.something.workers.dev/termos`
   - **Authorized domains:** `something.workers.dev`, without `https://` and without `mavie.`
3. Click **Save**.
4. Open <https://console.cloud.google.com/auth/audience>. Under **Publishing status**, click **Publish app** and confirm. It should then say **In production**. If the button is still grey, wait a few minutes and load the page again.
5. If Google asks you to send the app in for a review, stop there and don't invite anybody yet. Mavie asks only who somebody is, which normally needs none.

Anyone can choose their account at Google from then on. Only you and those you invite get into Mavie.

For each person:

1. In Mavie, open **Ajustes**, then **Convites**.
2. Type the address of their Google account and tap **Convidar**.
3. Tap **Copiar convite** and send it to them yourself. They open the link on their iPhone and follow [part 5](#part-5-on-the-iphone).

To end somebody's access, tap **Tirar o acesso** below their address. That erases all that they stored, and they need another Invitation to come back. Nothing in Mavie brings it back, and neither does it after somebody deleted their own account. But Cloudflare can restore the storage of an owner to any moment of the past 30 days, so technically you still could until then, with code of your own. Mavie tells people so before they delete their account.

---

## See that pushes arrive

There is nothing to tap for this. Mavie is ready to send you pushes when **Ajustes** says **Ligadas**, as in step 12 above. Whether they arrive shows with the next one of the day:

| Push | When it comes |
| --- | --- |
| The offer of something small | At 07:00 on a day that you move, after three such days in a row without moving |
| The first call to move | On the days that you chose, a quarter of an hour before their time. None comes before you said which days those are |
| An invitation to drink water | Around 13:00, 17:00 and 20:00, unless you had enough bottles by then or a call to move is close |
| The question about how you ate | Every day around 21:00, unless you already answered |

These are the times that Mavie comes with. If you changed them in **Ajustes**, yours count. After **Mais tarde**, the calls to move wait for half an hour, and an invitation to drink water that falls into that time is left out. On a day that you called off, or after two weeks without opening Mavie, fewer pushes come. During a vacation that you turned on under **Férias** in **Ajustes**, none come at all until the day you are back.

1. Close Mavie and lock the iPhone.
2. When the time comes, a notification should show by itself.
3. Tap it. Mavie should open where the notification leads: the question about how you ate opens that question, and all others open Mavie as usual.

If none comes:

- **Mavie says above every page that notifications stopped arriving:** tap **Consertar** there, and wait for the next push.
- **Ajustes** says anything but **Ligadas**: it also says what to do.
- **You opened Mavie on another device where you allowed its notifications:** pushes go to the device that opened it last. Open Mavie on the iPhone again.
- **Focus or Do Not Disturb is on:** the iPhone may hide the notification. Look in Notification Center.
- **None of these:** look for "Push not sent" in the logs of `mavie` in Cloudflare, which say why. [Check the CPU time](#check-the-cpu-time) describes where they are.

---

## Add Mavie again

The app updates itself, but the iPhone reads two things only when you add the app:

- **The icon.** It may keep an old one on the Home Screen.
- **A clear top.** An app that was added with a version from before Milestone 11 keeps a pale haze over the top of the picture, and a white clock that is hard to read over a light sky.

To get both, add Mavie again. It takes about five minutes. What you saved in Mavie stays: notes, times and settings. Only what isn't saved yet is on the phone alone. So first save a note that you are still writing and a **Ficha** that you are still putting together or renaming, and finish a **Treino** that is still running. If you marked sets without a signal, open Mavie with a connection and wait about ten seconds: they are then saved by themselves.

No pushes arrive meanwhile.

1. Hold your finger on the **Mavie** icon, tap **Remover App**, then **Apagar App**, then **Apagar**. The words can be a little different for a web app. Don't choose **Remover da Tela de Início**: Mavie would stay on the phone.
2. Open your app's address in **Safari**. If you signed in there once, you see your home there and not the steps, which changes nothing here.
3. Wait about ten seconds, then load the page again. Safari may first show an old copy of Mavie, and the iPhone would take the old settings from it.
4. Do [part 5](#part-5-on-the-iphone) again from step 2 to the end. If Mavie doesn't ask about notifications, the button is under the right icon at the top (**Ajustes**).

---

## Check the CPU time

Cloudflare's free plan limits how much computing each run may use. Its documentation says 10 ms for requests and 30 seconds for the part of Mavie that sends pushes, but not clearly what holds for that part on the free plan. So look at what really happens:

1. Open [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages) and click **mavie**.
2. Click **Observability**. Every run is in the list, and the ones that send pushes have a date and time as their message instead of an address. Cloudflare deletes its logs after a few days.
3. Click one of those and find `cpuTimeMs`, under `$workers`. That is its CPU time in milliseconds. To see only those runs, add the filter `$workers.eventType` = `alarm`.
4. Find `outcome` there too. It should say `ok`.
5. For a whole week at once, click **Metrics** and look at **CPU time**. That mixes the pushes with every other request.

If a run used too much, its `outcome` is `exceededCpu`, and **Metrics** counts it as **Exceeded CPU limit** under **Errors by outcome**. Its push may not have been sent then.

---

## See how Mavie is used

Mavie writes down that something happened, such as a check-in, under a random ID for each person. It never writes who that is, or what they wrote or answered. Whoever turned off **Anotar o uso** in **Ajustes** isn't counted. What each event means is in [`docs/measuring.md`](measuring.md).

This needs a terminal, and a token of its own, only for reading:

1. Open [API tokens](https://dash.cloudflare.com/profile/api-tokens), click **Create Token**, then **Create Custom Token**.
2. Name it `mavie usage`. Under **Permissions**, choose **Account**, **Account Analytics**, **Read**.
3. Create it and keep it in your password manager. Don't save it in GitHub: Mavie doesn't need it.
4. In a terminal, go to a folder of your own, outside this repository. Save one of the queries below there as `query.sql`.
5. Run this. It asks for the account ID from 1C and for the token, which it doesn't show:
   ```sh
   read -r "account?Account ID: "; read -rs "token?Token: "; echo
   curl "https://api.cloudflare.com/client/v4/accounts/$account/analytics_engine/sql" \
     --header @<(echo "Authorization: Bearer $token") --data-binary @query.sql
   ```
   That is for the Mac's own terminal (zsh). In bash, write `read -rp "Account ID: " account; read -rsp "Token: " token` instead.

Cloudflare keeps events for three months. If a query says that the table doesn't exist, no event was written yet.

A day of Mavie ends at 04:00, which is 07:00 in the time of these queries (UTC) if everyone lives in São Paulo's time zone. That is why each takes away 7 hours. `sampled` is 1 as long as Cloudflare kept every event. Above that it kept only some, and days may be missing.

**How many people used Mavie each week.** Pushes don't count, because nobody does anything for them:

```sql
SELECT
  toStartOfWeek(timestamp - INTERVAL '7' HOUR) AS week,
  count(DISTINCT index1) AS people,
  max(_sample_interval) AS sampled
FROM mavie_usage
WHERE blob1 NOT IN ('push_sent', 'account_deleted')
GROUP BY week
ORDER BY week
```

**On how many days each person had a check-in, for each week.** A week without any isn't in the list:

```sql
SELECT id, toStartOfWeek(day) AS week, count() AS days, max(sampled) AS sampled
FROM (
  SELECT
    index1 AS id,
    toStartOfDay(timestamp - INTERVAL '7' HOUR) AS day,
    max(_sample_interval) AS sampled
  FROM mavie_usage
  WHERE blob1 = 'check_in'
  GROUP BY id, day
)
GROUP BY id, week
ORDER BY id, week
```

**How many days pass from a Comeback to the next check-in.** A Comeback is what Mavie shows after some days without moving. Cloudflare can't compare one row with the next, so this lists the days with either, in order, and you count:

```sql
SELECT
  index1 AS id,
  toStartOfDay(timestamp - INTERVAL '7' HOUR) AS day,
  sumIf(_sample_interval, blob1 = 'comeback_shown') AS comebacks,
  sumIf(_sample_interval, blob1 = 'check_in') AS check_ins
FROM mavie_usage
WHERE blob1 IN ('comeback_shown', 'check_in')
GROUP BY id, day
ORDER BY id, day
```

For each ID, start at the first day with a Comeback after a check-in, and go down to the next day with a check-in. The days between the two dates are the answer. It is 0 if both are on the same line. If the list of that ID ends first, the person hasn't come back yet.

---

## If something goes wrong

| What you see | What to do |
| --- | --- |
| The run says **Not deployed** | Fix the secret it names, then do part 4 again |
| The **deploy** step fails with `Authentication error` | Do 1C and 1D again. Check that the token is for `mavie` and says **Editor** |
| The **deploy** step fails with `10089`, `You need to enable Analytics Engine` or `no_access_to_analytics_engine` | Do 1E, then part 4 again. Until then, the version before stays online and nothing is lost |
| The **deploy** step says the Worker doesn't exist, or it can't create it | The app in Cloudflare must be called exactly `mavie`. Do 1B again, then 1D |
| Google says `redirect_uri_mismatch` | Compare the address in 2D with your app's address, letter by letter. Changes at Google can take a few minutes |
| Google says `access_denied`, or that the app is being tested | If it is your account, add your address in 2C. If it is somebody you invited, publish the app as in [Invite somebody](#invite-somebody) |
| Google says `invalid_client` | Save `GOOGLE_CLIENT_ID` again, then do part 4 |
| Mavie shows how to add it to the Home Screen, but no **Entrar com o Google** | You are in a browser on the iPhone. Open Mavie from the Home Screen |
| "Por enquanto, só funciono no iPhone" | You are on Android. Use the iPhone |
| "Esta conta não tem acesso" | The account that it names has no Invitation. If it is yours, `HOST_EMAIL` is different from it |
| "Não consegui concluir a entrada" | Try once more. If it repeats, do 2D again from step 9, then part 4. You may need **Add secret** on the client's page to get a new one |
| "As notificações estão bloqueadas" | On the iPhone, open **Settings**, then **Notifications**, choose **Mavie** and turn on **Allow Notifications**. Then go back to Mavie |
| "No iPhone, as notificações só funcionam no app da Tela de Início" | You are in Safari. Open Mavie from the Home Screen |
| "Não consegui carregar" | Check your connection. If it repeats, open the last run in part 4 and look for **Deployed** |

To replace a value in GitHub, click the pencil next to its name and paste the new one. It reaches the app only after you do part 4 again.

<details>
<summary>Cloudflare has no "Hello World" starter, or no "Specified Workers"</summary>

GitHub can create the app itself, with a token that covers all the Workers in your account.

1. Skip 1B. In [Workers & Pages](https://dash.cloudflare.com/?to=/:account/workers-and-pages), find **Your subdomain**. Your app's address will be `https://mavie.` followed by it, for example `https://mavie.something.workers.dev`.
2. In 1D, choose **Entire Account** as the scope, then **Admin** for **Workers** and nothing else. If there is no such option, choose **Edit** for **Workers Scripts**.

After the first deployment, you can replace the token with one for `mavie` only.

</details>

<details>
<summary>Lost your phone, or think a value leaked?</summary>

- **Lost phone:** do 3B again with a new value, then part 4. That signs out every device.
- **Leaked Cloudflare token:** delete it in [Account API tokens](https://dash.cloudflare.com/?to=/:account/settings/api-tokens), then do 1D again.
- **Leaked Google secret:** open the client in 2D, add a new secret, save it, do part 4, then delete the old one.

</details>
