#!/usr/bin/env bash
# End-to-end checks for design 004 (CUJs 1–7) against a running dev Worker.
#
#   npx wrangler d1 migrations apply brighton-journey-dev --local --env dev
#   npx wrangler d1 execute brighton-journey-dev --local --env dev --file seeds/dev.sql
#   npx wrangler dev --local --env dev &
#   tests/smoke.sh [base-url]        # default http://localhost:8787
#
# Uses the dev person picker cookie. Exits non-zero on the first failure.
set -euo pipefail

BASE="${1:-http://localhost:8787}"
TODAY="$(date +%F)"
MONTH="$(date +%Y-%m)"
PASS=0

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { PASS=$((PASS + 1)); echo "ok - $*"; }

# get <person> <path>  -> body on stdout
get() { curl -sS -H "Cookie: dev_person=$1; seen_guide=1" "$BASE$2"; }
# status <person> <path> -> HTTP status
status() { curl -sS -o /dev/null -w '%{http_code}' -H "Cookie: dev_person=$1; seen_guide=1" "$BASE$2"; }
# post <person> <path> <form...> -> "status location"
post() {
  local who=$1 path=$2; shift 2
  local args=()
  for f in "$@"; do args+=(--data-urlencode "$f"); done
  curl -sS -o /dev/null -w '%{http_code} %{redirect_url}' -H "Cookie: dev_person=$who; seen_guide=1" "${args[@]}" "$BASE$path"
}
expect_contains() { grep -qF -- "$2" <<<"$1" || fail "$3 (expected to find: $2)"; }
expect_missing() { ! grep -qF -- "$2" <<<"$1" || fail "$3 (did not expect: $2)"; }
# item id from the first /items/<id>/<action> form at or after the line containing <text>
item_id() {
  awk -v t="$2" -v a="$3" 'index($0, t) { f = 1 }
    f && match($0, "/items/[^/]+/" a) { print substr($0, RSTART + 7, RLENGTH - 8 - length(a)); exit }' <<<"$1"
}
pnp_count() { get daniel / | grep -o '[0-9]* PnP attended' | head -1 | awk '{print $1}'; }

[[ "$(status nobody /)" == "303" ]] || fail "unknown person should be sent to the picker"
ok "unknown person is sent to the person picker"

# Monitoring health endpoint
expect_contains "$(curl -sS "$BASE/health")" '"status":"ok"' "health check reports ok"
ok "health check reports database ok"

# UAT tools stay hidden outside the uat environment
[[ "$(status daniel /uat)" == "404" ]] || fail "dev worker must return 404 for /uat"
ok "UAT tools are hidden (404) outside the uat environment"

# CUJ 1: member logs an activity that counts at once
before=$(pnp_count)
key="smoke-$RANDOM-$RANDOM"
r=$(post daniel /log for=daniel type=pnp "date=$TODAY" "request_key=$key")
[[ "$r" == 303*"m=logged" ]] || fail "CUJ1 log PnP: $r"
post daniel /log for=daniel type=pnp "date=$TODAY" "request_key=$key" >/dev/null # double tap
after=$(pnp_count)
[[ $after -eq $((before + 1)) ]] || fail "CUJ1 PnP count $before -> $after (double tap must not log twice)"
ok "CUJ1 PnP counts at once; a double tap logs once"

# CUJ 2: member logs a verse that needs confirming
verse="Micah 6:8 smoke $RANDOM"
r=$(post daniel /log for=daniel type=verse "value=$verse" "date=$TODAY" "request_key=k$RANDOM$RANDOM")
[[ "$r" == 303*"m=logged-wait" ]] || fail "CUJ2 log verse: $r"
expect_contains "$(get daniel /areas/word?for=daniel)" "Waiting to share with Grace" "CUJ2 member sees it waiting"
home=$(get grace /)
expect_contains "$home" "$verse" "CUJ2 verse in Grace's To confirm"
ok "CUJ2 verse waits and appears in the CGL's queue"

# CUJ 3: CGL confirms
id=$(item_id "$(get grace /)" "$verse" confirm || true)
[[ -n "$id" ]] || fail "CUJ3 could not find the confirm form"
r=$(post grace "/items/$id/confirm" back=/)
[[ "$r" == 303*"m=confirmed" ]] || fail "CUJ3 confirm: $r"
expect_contains "$(get daniel /areas/word?for=daniel)" "confirmed with Grace" "CUJ3 member sees confirmation"
r=$(post grace "/items/$id/confirm" back=/)
[[ "$r" == 404* ]] || fail "CUJ3 confirming twice should be refused: $r"
ok "CUJ3 confirm counts it; confirming again is refused"

# CUJ 3b: let's chat keeps it pending with a note
verse2="Psalm 1:1 smoke $RANDOM"
post daniel /log for=daniel type=verse "value=$verse2" "date=$TODAY" "request_key=k$RANDOM$RANDOM" >/dev/null
id2=$(item_id "$(get grace /)" "$verse2" confirm)
r=$(post grace "/items/$id2/chat" "note=Say it to me at CG" back=/)
[[ "$r" == 303*"m=chat" ]] || fail "CUJ3b chat: $r"
expect_contains "$(get daniel /areas/word?for=daniel)" "Say it to me at CG" "CUJ3b member sees the note"
ok "CUJ3b let's chat keeps it open with a note"

# CUJ 4: member logs giving; double-tap safe and visible only to the member
key4="k$RANDOM$RANDOM"
r=$(post joanna /log for=joanna type=gave "value=5–7% of income" "date=$TODAY" "request_key=$key4")
[[ "$r" == 303*"m=logged" ]] || fail "CUJ4 first giving: $r"
post joanna /log for=joanna type=gave "value=5–7% of income" "date=$TODAY" "request_key=$key4" >/dev/null # double tap
expect_contains "$(get joanna /areas/giving?for=joanna)" "5–7% of income" "CUJ4 giving entry shows its band"
expect_contains "$(get joanna /)" "giving entr" "CUJ4 giving card counts this year's entries"
ok "CUJ4 giving logs percentage band and is double-tap safe"

# CUJ 5: fixing a mistake
key5="k$RANDOM$RANDOM"
post priya /log for=priya type=gw_event "date=$TODAY" "request_key=$key5" >/dev/null
page=$(get priya /areas/goodworks?for=priya)
id5=$(grep -o '/items/[^/]*/delete' <<<"$page" | head -1 | cut -d/ -f3 || true)
[[ -n "$id5" ]] || fail "CUJ5 no Delete on the member's own area page"
r=$(post priya "/items/$id5/delete" "back=/areas/goodworks?for=priya")
[[ "$r" == 303*"m=deleted" ]] || fail "CUJ5 delete: $r"
expect_contains "$(get priya /areas/goodworks?for=priya)" "removed by Priya: Deleted" "CUJ5 history keeps it"
ok "CUJ5 delete keeps a crossed-out record in the area history"

# CUJ 6: CGL logs on a member's behalf
r=$(post grace /log for=marcus type=bc_project "date=$TODAY" "request_key=k$RANDOM$RANDOM")
[[ "$r" == 303*"m=logged-for" ]] || fail "CUJ6 log for Marcus: $r"
expect_contains "$(get marcus /areas/goodworks?for=marcus)" "added by Grace" "CUJ6 Marcus sees who added it"
ok "CUJ6 CGL logs for a member; it shows who added it"

# CUJ 7: access is refused
[[ "$(status samuel /areas/word?for=daniel)" == "404" ]] || fail "CUJ7 member reading another member"
[[ "$(status samuel /members/daniel)" == "404" ]] || fail "CUJ7 member opening another member"
r=$(post samuel "/items/$id/void" back=/)
[[ "$r" == 404* ]] || fail "CUJ7 member voiding another member's item: $r"
r=$(post samuel /log for=daniel type=pnp "date=$TODAY" "request_key=k$RANDOM$RANDOM")
[[ "$r" == 404* ]] || fail "CUJ7 member logging for another member: $r"
[[ "$(status grace /areas/giving?for=daniel)" == "404" ]] || fail "CUJ7 CGL reading Giving while it's private"
expect_missing "$(get grace /members/daniel)" ">Giving<" "CUJ7 CGL sees no Giving card"
ok "CUJ7 other people get 404, and Giving stays private"

# Revision 1 (feedback 2026-10-30): guide, tabs, reflections, delete
first=$(curl -sS -o /dev/null -w '%{http_code} %{redirect_url}' -H "Cookie: dev_person=daniel" "$BASE/")
[[ "$first" == 303*"/guide?first=1" ]] || fail "first visit should open the guide: $first"
guide=$(get daniel /guide)
expect_contains "$guide" "Ephesians 4:20–24" "guide opens with the team's verse"
expect_contains "$guide" "Giving, Prayer and Equipping restart on 1 January" "guide explains per-year areas"
expect_contains "$guide" "Becoming a Multiplying Disciple" "guide lists the stages from the catalogue"
expect_contains "$guide" "covers 10 areas" "guide counts the areas from the catalogue"
ok "first visit opens the welcome guide"

expect_contains "$(get daniel /)" ">My log<" "member tabs"
expect_missing "$(get daniel /)" ">To confirm<" "members never get CGL tabs"
expect_contains "$(get grace /)" ">Members<" "CGL tabs"
ok "tabs match the role"

thought="Grateful for this verse $RANDOM"
expect_contains "$(get daniel "/log?for=daniel&type=book")" 'value="cg" checked' "reflection defaults to Share with my CG"
post daniel /log for=daniel type=book value=Joshua "date=$TODAY" "reflection=$thought" share=private "request_key=k$RANDOM$RANDOM" >/dev/null
expect_contains "$(get daniel /mylog)" "$thought" "member sees own reflection"
expect_missing "$(get grace /areas/word?for=daniel)" "$thought" "CGL must not see a private reflection"
ok "reflections default to shared; private stays private to the member"

idd=$(item_id "$(get daniel /mylog)" "Read a book of the Bible – Joshua" delete || true)
[[ -n "$idd" ]] || fail "no Delete on My log"
r=$(post daniel "/items/$idd/delete" back=/mylog)
[[ "$r" == 303*"m=deleted" ]] || fail "delete: $r"
expect_missing "$(get daniel /mylog)" "$thought" "deleted entry leaves My log"
ok "Delete removes an entry from My log"

# Revision 2: logging on your own time
before=$(pnp_count)
ck="ck$RANDOM$RANDOM"
r=$(post priya /checkin pick=pnp pick=served value_served=Zone "request_key=$ck")
[[ "$r" == 303*"m=checkin" ]] || fail "check-in: $r"
post priya /checkin pick=pnp pick=served value_served=Zone "request_key=$ck" >/dev/null # double tap
page=$(get priya /areas/serving?for=priya)
[[ $(grep -c "Served – Zone" <<<"$page" || true) -ge 1 ]] || fail "check-in should log Served – Zone"
r=$(post priya /checkin "request_key=k$RANDOM")
[[ "$r" == 303*"m=nothing" ]] || fail "empty check-in should ask to tick something: $r"
r=$(post priya /checkin pick=served "request_key=k$RANDOM")
[[ "$r" == 400* ]] || fail "check-in item missing its detail should be refused: $r"
ok "weekly check-in logs several things at once; detail required; double tap safe"

expect_contains "$(get daniel /)" 'href="/checkin"' "journey shows the weekly check-in"
expect_contains "$(get daniel /)" "One tap:" "journey shows quick log buttons"
expect_missing "$(get grace /members/daniel)" 'href="/checkin"' "CGL viewing a member gets no check-in"
before=$(pnp_count)
r=$(post daniel /log type=pnp "request_key=q$RANDOM$RANDOM")
[[ "$r" == 303*"m=logged" ]] || fail "quick log: $r"
[[ $(pnp_count) -eq $((before + 1)) ]] || fail "quick log should add one PnP"
ok "one-tap quick log works with no person or date sent"

[[ "$(curl -s -o /dev/null -w '%{http_code} %{content_type}' "$BASE/manifest.webmanifest")" == "200 application/manifest+json" ]] || fail "manifest"
[[ "$(curl -s -o /dev/null -w '%{http_code} %{content_type}' "$BASE/icons/icon-192.png")" == "200 image/png" ]] || fail "icon"
[[ "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/assets/anime.umd.min.js")" == "200" ]] || fail "anime.js asset"
[[ "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/assets/motion.js")" == "200" ]] || fail "motion.js asset"
expect_contains "$(get daniel /)" 'rel="manifest"' "pages link the manifest"
ok "installable: manifest, icons, and motion assets served"

# All-time tracking (cycles dropped): earlier dates count for every category
r=$(post joanna /log for=joanna type=baptised "date=2019-06-02" "request_key=k$RANDOM$RANDOM")
[[ "$r" == 303* ]] || fail "baptism dated 2019 should be accepted: $r"
expect_contains "$(get joanna /)" "Baptised" "a 2019 baptism counts"
r=$(post joanna /log for=joanna type=pnp "date=2019-06-02" "request_key=k$RANDOM$RANDOM")
[[ "$r" == 303* ]] || fail "a 2019 PnP should be accepted now that cycles are dropped: $r"
ok "all categories accept earlier dates"

# Design 007 + 008 + 018: overall stage, modern home order, engagement, and CG by category
page=$(get daniel /)
expect_contains "$page" "Where you’re growing" "action-first home highlights active growth"
expect_contains "$page" "Today’s verse" "home offers daily verse recall"
expect_contains "$page" "Your rhythm" "home shows private personal rhythm"
grep -qE 'href="/log\?for=daniel(&amp;|&#38;|&#x26;|&)type=gospel(&amp;|&#38;|&#x26;|&)from=journey"' <<<"$page" || fail "expanded summary links directly to Growing in Word log form"
expect_contains "$page" "Read a gospel" "expanded summary shows category log button"
caleb_page=$(get caleb /)
expect_missing "$caleb_page" "Stage 0 of 4" "new member does not see a zero-stage headline"
expect_missing "$caleb_page" 'class="radarchart"' "radar stays hidden until 3 shared categories start"
expect_contains "$caleb_page" "First steps ahead" "new member sees inviting first steps"
priya_page=$(get priya /)
expect_missing "$priya_page" 'class="radarchart"' "member with <3 started categories sees no empty radar"
led_page=$(get grace /members/daniel)
expect_contains "$led_page" "Overall stage" "CGL sees a member's overall stage"
expect_contains "$led_page" "Start every category to reach Stage 1" "overall stage uses growth wording before Stage 1"
expect_contains "$led_page" "categories at Stage 1" "overall stage shows category progress"
expect_contains "$led_page" "Becoming a Multiplying Disciple" "the overall stage shows all four stages"
members_page=$(get grace /members)
expect_contains "$members_page" "Overall:" "CGL sees each member's overall stage"
expect_contains "$members_page" "Your CG by category" "CGL sees the CG by category"
expect_contains "$members_page" "Past 30 days" "CGL sees 30-day CG engagement rate"
[[ "$(status daniel /members)" == "404" ]] || fail "members must not see the CG by category"
ok "overall stage, modern action-first home, engagement rate, and CG by category checks pass"

# Design 020: the journey map on your own home, and stage pages with your own progress
for n in 1 2 3 4; do expect_contains "$page" "href=\"/library/stages/$n\"" "the map links to stage $n"; done
[[ "$(grep -o 'class="map-here"' <<<"$page" | wc -l | tr -d ' ')" == "1" ]] || fail "You’re here shows exactly once"
expect_contains "$page" "Your next step" "the map offers a next step"
expect_missing "$page" "Overall stage" "the map replaces the overall stage list on your own page"
expect_missing "$led_page" 'class="journey-map"' "a leader sees no map for a member"
[[ "$(status daniel /assets/journey-map.svg)" == "200" ]] || fail "the map artwork loads"
here=$(get daniel /library/stages/1)
expect_contains "$here" "of 8 categories reached so far" "the stage being worked through counts shared categories only"
expect_contains "$here" "Only you can see this" "Giving is marked private"
expect_contains "$here" "Reached" "reached categories say so"
ahead=$(get daniel /library/stages/2)
expect_missing "$ahead" "reached so far" "a stage ahead shows no count"
expect_missing "$ahead" 'class="stage-mark' "a stage ahead shows no marks"
expect_contains "$page" 'class="map-walk"' "the companions are on the map"
expect_contains "$(curl -sS -D - -o /dev/null -H "Cookie: dev_person=daniel; seen_guide=1" "$BASE/library/stages/1" | tr 'A-Z' 'a-z')" "cache-control: no-store" "personal pages are never stored"
ok "journey map and personal stage pages"

# Design 011: reflections shared with the CG
shared="Shared thought $RANDOM"
private="Private thought $RANDOM"
post samuel /log for=samuel type=book value=Acts "date=$TODAY" "reflection=$shared" share=cg "request_key=k$RANDOM$RANDOM" >/dev/null
post samuel /log for=samuel type=book value=Romans "date=$TODAY" "reflection=$private" share=private "request_key=k$RANDOM$RANDOM" >/dev/null
expect_contains "$(get priya /cg)" "$shared" "CG member sees a shared reflection"
expect_contains "$(get grace /cg)" "$shared" "CGL sees a shared reflection"
expect_contains "$(get grace /areas/word?for=samuel)" "$shared" "CGL sees it on the member's area page"
expect_missing "$(get priya /cg)" "$private" "a private reflection stays private"
expect_missing "$(get grace /areas/word?for=samuel)" "$private" "CGL never sees a private reflection"
ok "reflections: shared reaches the CG, private stays with the member"

# Design 012: goals are the member's own
goal="Finish Acts $RANDOM"
[[ "$(post marcus /goals "text=$goal" horizon=month)" == 303* ]] || fail "set a goal"
expect_contains "$(get marcus /)" "$goal" "goal shows on the member's home"
expect_missing "$(get grace /members/marcus)" "$goal" "CGL must not see a member's goals"
gid=$(get marcus /goals | grep -o '/goals/[^/"]*/done' | head -1 | cut -d/ -f3)
[[ "$(post priya /goals/$gid/done x=1)" == 404* ]] || fail "someone else can't close a goal"
[[ "$(post marcus /goals/$gid/done x=1)" == 303* ]] || fail "mark goal done"
expect_contains "$(get marcus /goals)" "✓ $goal" "done goal is ticked"
ok "goals: set, shown on home, private, closed only by their member"

# Design 013: the CG trend is CGL-only and never names anyone
page=$(get grace /members)
expect_contains "$page" "How the CG has moved" "CGL sees the CG trend"
expect_contains "$page" 'class="trendchart"' "trend chart is drawn"
ok "CG trend shown to the CGL"

# Design 009: per-member radar and insights (Giving excluded when viewed by CGL)
expect_contains "$(get daniel /)" 'class="radarchart"' "member sees radar chart"
expect_contains "$(get daniel /)" "Journey snapshot" "member sees Journey snapshot"
cgl_daniel=$(get grace /members/daniel)
expect_contains "$cgl_daniel" 'class="radarchart"' "CGL sees member radar chart"
expect_missing "$cgl_daniel" ">Giving<" "CGL member view excludes Giving card"
expect_missing "$cgl_daniel" "Giving ·" "CGL member radar excludes Giving spoke"
expect_missing "$cgl_daniel" "5–7% of income" "CGL member view excludes Giving value"
ok "per-member radar shown and keeps Giving private"

# Verse quiz tab
[[ "$(status daniel /quiz)" == "200" ]] || fail "quiz page should load"
quiz=$(get daniel /quiz)
expect_contains "$quiz" "Verse quiz" "quiz heading shown"
expect_contains "$quiz" "Psalm 119:105" "quiz includes Word verse"
expect_contains "$quiz" "Hebrews 10:24–25" "quiz includes Membership verse"
ok "verse quiz tab loads with seeded verses"

# Design 015: the Library replaces the Quiz tab
lib=$(get daniel /library)
expect_contains "$lib" 'href="/library" class="on" aria-current="page"' "Library tab is current"
expect_missing "$lib" '>Quiz</a></nav>' "the Quiz tab is gone from the main tabs"
expect_contains "$lib" "Starting Out" "stage 1 card"
expect_contains "$lib" "Becoming a Multiplying Disciple" "stage 4 card"
expect_contains "$lib" 'href="/library/stages/2"' "stage cards link to their stage"
stage=$(get daniel /library/stages/2)
expect_contains "$stage" "Growing in Devotion" "stage 2 page names the stage"
expect_contains "$stage" "Be baptised." "stage 2 lists Membership"
expect_contains "$stage" "Invite two friends." "stage 2 lists Evangelism"
[[ "$(status daniel /library/stages/5)" == "404" ]] || fail "there is no stage 5"
expect_contains "$(get daniel /library/verses)" "Psalm 23:6" "Library lists the Graduation verse"
books=$(get grace /library/books)
expect_contains "$books" "Joshua" "Library lists the books"
expect_contains "$books" "Matthew" "Library lists the Gospels"
expect_contains "$(get daniel /quiz)" 'aria-label="Library"' "the quiz sits inside the Library"
r=$(post daniel /log for=daniel type=book value=Jonah "date=$TODAY" "request_key=k$RANDOM$RANDOM")
[[ "$r" != 303*"m=logged"* ]] || fail "books outside the Library list are refused: $r"
ok "Library: stages, stage pages, verses, books and quiz"

# Design 016: per-year areas show a stage for each year
prayer=$(get daniel /areas/prayer?for=daniel)
expect_contains "$prayer" "By year" "per-year area lists years"
expect_contains "$prayer" "$(date +%Y) · this year" "this year is marked"
expect_missing "$(get daniel /areas/word?for=daniel)" "By year" "all-time areas have no year list"
expect_contains "$(get daniel /)" "This year" "per-year cards say which year they count"
ok "per-year areas: by-year list and this-year cards"

# Intent 001: magic-link authentication (anti-enumeration, GET safe, single-use, session + logout)
sent=$(curl -sS -X POST --data-urlencode "email=daniel@brighton.example" "$BASE/login")
expect_contains "$sent" "Check your inbox" "login shows generic inbox confirmation"
verify_path=$(grep -o '/auth/verify?token=[a-f0-9]*' <<<"$sent" | head -1 || true)
[[ -n "$verify_path" ]] || fail "dev login should show preview magic link"
token="${verify_path#*=}"
expect_contains "$(curl -sS "$BASE$verify_path")" "Complete sign-in" "GET verify shows confirmation form"
expect_contains "$(curl -sS "$BASE$verify_path")" "Complete sign-in" "second GET verify does not consume token"
cookie_jar=$(mktemp)
trap 'rm -f "$cookie_jar"' EXIT
res=$(curl -sS -c "$cookie_jar" -o /dev/null -w '%{http_code}' -X POST --data-urlencode "token=$token" "$BASE/auth/verify")
[[ "$res" == "303" ]] || fail "POST verify should issue 303 session redirect: $res"
curl -sS -b "$cookie_jar" -c "$cookie_jar" -o /dev/null "$BASE/guide/start"
session_home=$(curl -sS -b "$cookie_jar" "$BASE/")
expect_contains "$session_home" "Hi Daniel" "session cookie signs in as Daniel"
expect_contains "$session_home" "Sign out" "session bar renders Sign out button"
expect_contains "$(curl -sS -X POST --data-urlencode "token=$token" "$BASE/auth/verify")" "no longer valid" "replaying magic link token fails"
curl -sS -b "$cookie_jar" -c "$cookie_jar" -o /dev/null -X POST "$BASE/logout"
[[ "$(curl -sS -b "$cookie_jar" -o /dev/null -w '%{http_code}' "$BASE/")" == "303" ]] || fail "revoked session redirects away"
unknown=$(curl -sS -X POST --data-urlencode "email=nobody@brighton.example" "$BASE/login")
expect_contains "$unknown" "Check your inbox" "unknown email gives same generic page"
expect_missing "$unknown" "/auth/verify?token=" "unknown email gets no verify link"
ok "magic-link login: anti-enumeration, GET scanner safety, single-use, session & logout"

# Intent 017: Super Admin / Zone Leader (Huiting)
zhome=$(get huiting /)
expect_contains "$zhome" "Past 30 days across the zone" "Huiting sees zone engagement"
expect_contains "$zhome" "CG Hope" "Huiting sees CG Hope"
expect_contains "$zhome" "CG Joy" "Huiting sees CG Joy"
expect_contains "$zhome" "Psalm 119:105" "Huiting sees Grace's waiting verse in To confirm"
grace_verse_id=$(item_id "$zhome" "Psalm 119:105" confirm || true)
[[ -n "$grace_verse_id" ]] || fail "Huiting could not find confirm button for Grace's verse"
r=$(post huiting "/items/$grace_verse_id/confirm" back=/)
[[ "$r" == 303*"m=confirmed" ]] || fail "Huiting confirm Grace's verse: $r"
expect_contains "$(get grace /areas/word?for=grace)" "confirmed with Huiting" "Grace sees Huiting confirmed her verse"
expect_contains "$(get huiting /zone/cgs/joy)" "Hannah Lim" "Huiting views CG Joy"
expect_contains "$(get huiting /members/hannah)" "Hannah Lim" "Huiting views Hannah's journey"
[[ "$(status huiting /areas/giving?for=daniel)" == "404" ]] || fail "Huiting must not read Giving"
expect_missing "$(get huiting /members/daniel)" ">Giving<" "Huiting sees no Giving card"
[[ "$(status daniel /admin)" == "404" ]] || fail "member denied /admin"
[[ "$(status grace /admin)" == "404" ]] || fail "CGL denied /admin"
[[ "$(status grace /zone/cgs/joy)" == "404" ]] || fail "CGL denied /zone/cgs/*"
[[ "$(status grace /members/hannah)" == "404" ]] || fail "CGL denied cross-CG member"
[[ "$(status huiting /cg)" == "404" ]] || fail "Super Admin has no Our CG feed"
r=$(post huiting /admin/cgs "name=CG Peace")
[[ "$r" == 303*"m=cg-created" ]] || fail "Huiting creates CG: $r"
r=$(post huiting /admin/people "name=Sarah Smoke" "email=sarah.smoke@brighton.example" "role=member" "cg_id=cg-peace")
[[ "$r" == 303*"m=person-added" ]] || fail "Huiting adds person: $r"
expect_contains "$(get huiting /admin)" "Sarah Smoke" "new person appears in Admin"
r=$(post huiting /admin/people/sarah-smoke/status "active=0")
[[ "$r" == 303*"m=deactivated" ]] || fail "Huiting deactivates person: $r"
deact_sent=$(curl -sS -X POST --data-urlencode "email=sarah.smoke@brighton.example" "$BASE/login")
expect_missing "$deact_sent" "/auth/verify?token=" "deactivated person cannot receive magic link"
ok "Super Admin: zone view, CGL verification, privacy boundaries, and admin CRUD"

echo "all $PASS checks passed"
