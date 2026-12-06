#!/usr/bin/env python3
"""Simulated owner + agent running the 700 sq ft basement through bpm, day by day.

It plays two roles against the HTTP API: the *agent* (reads `brief`, acts on `next_actions`
using drafts and ops, as an LLM agent would) and the *world* (vendors reply with quotes after
delays, crews finish work late, inspectors pass or fail). It exists to find weak spots in the
tools: dead ends, stale states, missing affordances. All vendors are fictional demo data.

Usage: basement_sim.py [--base http://localhost:8787] [--project sim-basement] [--seed 7] [--until 2027-06-30]
"""
import argparse, json, random, sys, urllib.request, urllib.error, datetime as dt

ap = argparse.ArgumentParser()
ap.add_argument('--base', default='http://localhost:8787')
ap.add_argument('--project', default='sim-basement')
ap.add_argument('--seed', type=int, default=7)
ap.add_argument('--start', default='2026-12-07')
ap.add_argument('--until', default='2027-07-31')
ap.add_argument('--verbose', action='store_true')
args = ap.parse_args()
rnd = random.Random(args.seed)
today = dt.date.fromisoformat(args.start)
problems = []   # weak spots found
log = []

def api(method, path, body=None, actor='agent:sim'):
    req = urllib.request.Request(args.base + path, method=method, data=json.dumps(body).encode() if body is not None else None,
                                 headers={'content-type': 'application/json', 'x-actor': actor, 'x-today': today.isoformat()})
    try:
        with urllib.request.urlopen(req) as r:
            return json.loads(r.read() or b'null')
    except urllib.error.HTTPError as e:
        raise RuntimeError(f'{method} {path}: {e.code} {e.read().decode()[:300]}')

def tool(name, a=None, actor='agent:sim'):
    r = api('POST', f'/api/projects/{args.project}/tool/{name}', a or {}, actor)
    return r

def ok(name, a=None, actor='agent:sim'):
    r = tool(name, a, actor)
    if not r['ok']:
        problems.append(f'{today} tool {name} {json.dumps(a)[:160]} -> {r["error"]}')
    return r

def say(msg):
    log.append(f'{today} {msg}')
    if args.verbose: print(f'{today} {msg}')

# ---- fictional vendor pool (demo data, not real businesses) ----
POOL = {
 'design': ['Alder & Finch Design', 'Plumb Line Drafting', 'Northgate Home Plans'],
 'structural': ['Keel Structural PE', 'Beamwell Engineering', 'Truss & Co Engineers'],
 'permit': ['Permit Pilot LLC', 'Greenlight Expediting', 'Clerk Whisperer Services'],
 'waterproofing': ['DryRight Basements', 'Sump Savvy', 'Below Grade Seal'],
 'radon': ['Clear Air Radon', 'Stack Effect Mitigation', 'Safe Slab Radon'],
 'windows': ['Daylight Egress Co', 'Wellspring Window Wells', 'Cutline Concrete & Egress'],
 'demolition': ['Haul Brothers Demo', 'Clean Slate Demolition', 'Tear Down Tim'],
 'framing': ['Straightedge Framing', 'Northline Carpentry', 'Plate & Stud Crew'],
 'plumbing': ['Keystone Plumbing', 'Bluebird Plumbing', 'Iron Pipe Co'],
 'electrical': ['Volt Brothers Electric', 'Ampere & Sons', 'Circuit Sam Electric'],
 'hvac': ['Draft Dodgers HVAC', 'Mini Split Masters', 'Comfort Loop Heating & Air'],
 'insulation': ['Seal & Stuff Insulation', 'Rimjoist Heroes', 'R-Value Rob'],
 'drywall': ['Smooth Wall Drywall', 'Mud & Tape Pros', 'Level Four Finishers'],
 'paint': ['Brushstroke Painters', 'Two Coat Co', 'Edge Cutters Painting'],
 'tile': ['Grout Gurus', 'Pan & Flood Tile', 'Mosaic Mike Tile'],
 'flooring': ['Plank & Pad Flooring', 'LVP Lane Installers', 'Floorline Co'],
 'carpentry': ['Casing & Base Finish Carpentry', 'Trim Tab Carpenters', 'Door Hang Dan'],
 'cabinets': ['Vanity Fair Cabinets', 'Shaker Square Millwork', 'RTA Ready Cabinets'],
 'general': ['Cornerstone GC', 'Plan B Builders', 'Sidekick Project Managers'],
 'fireplace': ['Hearth & Heat', 'Burn Right Fireplaces', 'Flame Fitters'],
 'landscaping': ['Grade & Gutter Pros'],
 'concrete': ['Slab Patch Concrete'],
 'testing': ['Lab Rat Testing', 'Radon & Mold Check'],
}
NO_HIRE = {'owner', 'inspector', 'supplier', 'permit_office'}

def pending_actions():
    return ok('next_actions')['value']

brief0 = ok('brief')
if not brief0['ok']:
    sys.exit('cannot read project: ' + str(brief0))

quotes_due = []   # (due_date, party, package_id, base_price_cents, itemized)
replies_due = []  # (due_date, kind, payload)
briefed = set()
seen_issue = False

def project():
    return ok('get', {'collection': 'project'})['value']

def package(p, pid): return next(x for x in p['packages'] if x['id'] == pid)

def vendor_quote_price(pkg, party_name):
    lo, hi = pkg['budget'] or (100000, 400000)
    mid = (lo + hi) / 2
    factor = 0.7 + (hash(party_name) % 100) / 100 * 0.8   # 0.7 .. 1.5
    return int(mid * factor * 0.85 / 100) * 100

def agent_step(p):
    """One pass of the agent policy over next_actions. Returns number of actions taken."""
    taken = 0
    acts = pending_actions()
    seen_kinds = {}
    for a in acts:
        k = a['kind']
        if seen_kinds.get(k, 0) >= 6:  # keep steps bounded per kind
            continue
        seen_kinds[k] = seen_kinds.get(k, 0) + 1
        pkg_id = a.get('package'); party = a.get('party')
        if k == 'find_contractors':
            pkg = package(p, pkg_id)
            names = POOL.get(pkg['trade'], [])
            for n in names[:3]:
                r = tool('add_party', {'name': n, 'kind': 'contractor', 'trades': [pkg['trade']], 'email': n.split()[0].lower() + '@demo.example', 'source': 'sim directory'})
                if r['ok']: taken += 1; say(f'agent added {n} ({pkg["trade"]})')
                elif 'already exists' not in (r['error'] or ''): problems.append(f'{today} add_party {n}: {r["error"]}')
        elif k in ('contact', 'brief_scope', 'rebrief_scope'):
            d = tool('draft', {'kind': 'scope_brief', 'party': party, 'package': pkg_id})
            if not d['ok']: problems.append(f'{today} draft scope_brief failed: {d["error"]}'); continue
            body = d['value']['body']
            import re
            if re.search(r'\bR-\d{3}\b', body): problems.append(f'{today} draft leaks internal requirement ids')
            ok('log_interaction', {'party': party, 'channel': 'email', 'summary': 'Sent scope brief: ' + d['value']['subject'], 'package': pkg_id, 'follow_up_on': (today + dt.timedelta(days=4)).isoformat()})
            ok('record_understanding', {'party': party, 'package': pkg_id, 'items': [], 'briefed': True})
            replies_due.append((today + dt.timedelta(days=rnd.randint(1, 3)), 'understanding', {'party': party, 'package': pkg_id}))
            quotes_due.append((today + dt.timedelta(days=rnd.randint(3, 9)), party, pkg_id))
            taken += 1; say(f'agent briefed {party} on {pkg_id}')
        elif k == 'follow_up':
            d = tool('draft', a['suggest']['args'] if a.get('suggest') else {'kind': 'followup', 'party': party})
            if d['ok']:
                ok('log_interaction', {'party': party, 'channel': 'email', 'summary': 'Followed up', 'package': pkg_id})
                # mark previous follow-ups done
                for i in p['interactions']:
                    if i['party_id'] == party and i.get('follow_up_on') and not i['follow_up_done']:
                        ok('complete_follow_up', {'interaction': i['id']})
                taken += 1
        elif k == 'clarify_mismatch':
            d = tool('draft', {'kind': 'clarification', 'party': party, 'package': pkg_id})
            if d['ok']:
                ok('log_interaction', {'party': party, 'channel': 'email', 'summary': 'Sent scope clarification', 'package': pkg_id})
                pk = package(p, pkg_id)
                cov = ok('scope_coverage', {'package': pkg_id})['value']
                row = next(r for r in cov['rows'] if r['party_id'] == party)
                items = [{'requirement': c['requirement_id'], 'grasp': 'in_writing'} for c in row['cells'] if c['grasp'] in ('mismatch',)]
                ok('record_understanding', {'party': party, 'package': pkg_id, 'items': items})
                taken += 1; say(f'agent resolved mismatch with {party}')
        elif k == 'itemize':
            qid = a['suggest']['args']['quote']
            tool('draft', a['suggest']['args'])
            replies_due.append((today + dt.timedelta(days=2), 'itemize', {'quote': qid}))
            ok('log_interaction', {'party': party, 'channel': 'email', 'summary': 'Requested itemization', 'package': pkg_id})
            taken += 1
        elif k == 'negotiate':
            qid = a['suggest']['args']['quote']
            adv = ok('advise_counter', {'quote': qid})['value']
            d = ok('draft', {'kind': 'counteroffer', 'quote': qid, 'strategy': 'price', 'tone': 'firm'})
            q = next(x for x in p['quotes'] if x['id'] == qid)
            if not any(n['party_id'] == q['party_id'] and n['package_id'] == q['package_id'] for n in p['negotiations']):
                ok('start_negotiation', {'party': q['party_id'], 'package': q['package_id'], 'target': adv['target_cents'] / 100, 'walk_away': adv['walk_away_cents'] / 100})
            ok('log_round', {'party': q['party_id'], 'package': q['package_id'], 'from': 'owner', 'amount': adv['anchor_cents'] / 100, 'message': 'Counter sent', 'quote': qid})
            replies_due.append((today + dt.timedelta(days=rnd.randint(1, 3)), 'counter_reply', {'quote': qid, 'anchor': adv['anchor_cents'], 'their': adv['their_cents']}))
            taken += 1; say(f'agent countered {qid} at {adv["anchor_cents"]/100:.0f}')
        elif k == 'order':
            # place the order: find the order task by text match
            for t in p['tasks']:
                if t['order'] and t['status'] == 'not_started' and (t['lead_item'] and t['lead_item'] in a['text'] or t['name'] in a['text']):
                    r = tool('set_task_status', {'task': t['id'], 'status': 'in_progress'})
                    if r['ok']: taken += 1; say(f'agent placed order {t["name"]}')
                    else: problems.append(f'{today} cannot start order task {t["id"]}: {r["error"]}')
                    break
        elif k == 'hire':
            if not pkg_id: continue
            cmp_ = tool('compare_quotes', {'package': pkg_id})
            if not cmp_['ok']: problems.append(f'{today} compare_quotes: {cmp_["error"]}'); continue
            rows = [r for r in cmp_['value']['rows'] if not r['expired'] and r['status'] in ('received', 'shortlisted', 'countered')]
            if not rows:
                if 'refreshed' in a['text'] or 'no live quote' in a['text']:
                    for pt in {q['party_id'] for q in p['quotes'] if q['package_id'] == pkg_id}:
                        if not any(x[1] == pt and x[2] == pkg_id for x in quotes_due):
                            ok('log_interaction', {'party': pt, 'channel': 'email', 'summary': 'Asked for refreshed quote', 'package': pkg_id})
                            quotes_due.append((today + dt.timedelta(days=rnd.randint(2, 5)), pt, pkg_id)); taken += 1
                continue
            best = min(rows, key=lambda r: r['rank'])
            if 'Award' not in a['text']: continue
            r = tool('accept_quote', {'quote': best['quote_id']})
            if r['ok']: taken += 1; say(f'agent hired {best["party_name"]} for {pkg_id}')
            else: problems.append(f'{today} accept_quote {best["quote_id"]}: {r["error"]}')
        elif k == 'quote_expiry':
            pass
    return taken

def world_step(p):
    """The outside world reacts: vendors reply, crews work, inspectors inspect."""
    global quotes_due, replies_due
    changed = 0
    # understanding replies
    for item in [r for r in replies_due if r[0] <= today]:
        _, kind, pl = item
        if kind == 'understanding':
            pkg = package(p, pl['package'])
            items = []
            for r in pkg['requirements']:
                g = rnd.choices(['confirmed', 'assumed', 'mismatch', 'excluded', 'in_writing'], [55, 20, 8, 5, 12])[0]
                items.append({'requirement': r['id'], 'grasp': g, 'their_version': {'mismatch': 'thought it was lighter duty', 'excluded': 'normally the GC does that', 'assumed': 'assumed standard'}.get(g, '')})
            ok('record_understanding', {'party': pl['party'], 'package': pl['package'], 'items': items}, actor='user')
        elif kind == 'counter_reply':
            q = next(x for x in p['quotes'] if x['id'] == pl['quote'])
            new_total = max(int(pl['anchor'] * 1.0), int(pl['their'] * rnd.uniform(0.93, 0.98))) / 100
            ok('log_round', {'party': q['party_id'], 'package': q['package_id'], 'from': 'vendor', 'amount': new_total, 'message': 'Can do a bit better'}, actor='user')
            lines = [{'desc': l['desc'], 'total': l['total_cents'] / 100 * new_total * 100 / max(1, sum(x['total_cents'] for x in q['lines'] if not x['optional']) or q['lump_sum_cents']) if q['lines'] else 0, 'requirements': l['requirement_ids'], 'allowance': l['allowance']} for l in q['lines']]
            body = {'party': q['party_id'], 'package': q['package_id'], 'milestones': [{'label': 'Deposit', 'percent': 10}, {'label': 'Rough-in', 'percent': 50}, {'label': 'Final', 'percent': 40}], 'revision_of': q['id'], 'warranty_months': 12, 'permit_included': True, 'duration_days': q.get('duration_days') or 5, 'lead_days': q.get('lead_days') or 7}
            if lines: body['lines'] = lines
            else: body['lump_sum'] = new_total
            ok('add_quote', body, actor='user')
            ok('set_quote_status', {'quote': q['id'], 'status': 'superseded'}, actor='user') if False else None
        elif kind == 'itemize':
            q = next(x for x in p['quotes'] if x['id'] == pl['quote'])
            if q['lump_sum_cents']:
                pkg = package(p, q['package_id'])
                n = len(pkg['requirements'])
                share = q['lump_sum_cents'] / 100 / n
                ok('add_quote', {'party': q['party_id'], 'package': q['package_id'], 'revision_of': q['id'], 'lines': [{'desc': r['text'], 'total': round(share, 2), 'requirements': [r['id']]} for r in pkg['requirements']], 'milestones': [{'label': 'Deposit', 'percent': 15}, {'label': 'Draw', 'percent': 50}, {'label': 'Final', 'percent': 35}], 'warranty_months': 12, 'permit_included': True}, actor='user')
        changed += 1
    replies_due = [r for r in replies_due if r[0] > today]
    # new quotes arrive
    for item in [x for x in quotes_due if x[0] <= today]:
        _, party, pkg_id = item
        pkg = package(p, pkg_id)
        pty = next(x for x in p['parties'] if x['id'] == party)
        if any(q['party_id'] == party and q['package_id'] == pkg_id and q['status'] in ('received','shortlisted','countered') and not (q.get('valid_until') and q['valid_until'] < today.isoformat()) for q in p['quotes']): continue
        price = vendor_quote_price(pkg, pty['name'])
        itemized = rnd.random() < 0.65
        body = {'party': party, 'package': pkg_id, 'warranty_months': rnd.choice([None, 12, 24]), 'duration_days': rnd.randint(2, 10), 'lead_days': rnd.randint(7, 40), 'permit_included': rnd.choice([True, False, None]),
                'valid_until': (today + dt.timedelta(days=rnd.randint(14, 45))).isoformat(),
                'milestones': rnd.choice([[{'label': 'Deposit', 'percent': 50}, {'label': 'Final', 'percent': 50}], [{'label': 'Deposit', 'percent': 10}, {'label': 'Mid', 'percent': 50}, {'label': 'Final', 'percent': 40}], []])}
        reqs = pkg['requirements']
        if itemized and reqs:
            lines = []
            covered = [r for r in reqs if rnd.random() < 0.85] or reqs[:1]
            share = price / 100 / len(covered)
            for r in covered:
                lines.append({'desc': r['text'][:70], 'total': round(share * rnd.uniform(0.8, 1.2), 2), 'requirements': [r['id']], 'allowance': rnd.random() < 0.1})
            body['lines'] = lines
        else:
            body['lump_sum'] = price / 100
        body = {k: v for k, v in body.items() if v is not None}
        r = tool('add_quote', body, actor='user')
        if r['ok']: say(f'quote from {pty["name"]} for {pkg["title"]}: ${price/100:,.0f}')
        else: problems.append(f'{today} world add_quote failed: {r["error"]}')
        changed += 1
    quotes_due = [x for x in quotes_due if x[0] > today]
    return changed

def execution_step(p):
    """Crews do the work according to the schedule, with random slips; agent/owner records progress."""
    global seen_issue
    sch = ok('schedule')['value']
    byid = {t['id']: t for t in p['tasks']}
    n = 0
    for r in sch['rows']:
        t = byid[r['task_id']]
        if t['status'] == 'done': continue
        start = dt.date.fromisoformat(r['start']); end = dt.date.fromisoformat(r['end'])
        hirable = t['trade'] not in NO_HIRE and t['party_id'] is None and t['package_id']
        if t['order']:
            # order tasks complete when delivery window passes
            if t['status'] == 'in_progress' and end < today:
                if ok('set_task_status', {'task': t['id'], 'status': 'done'}, actor='user')['ok']: n += 1
            continue
        if hirable and not t['trade'] in ('owner',):
            continue  # nobody hired yet: the work cannot start (and the agent should be hiring)
        if t['status'] == 'not_started' and start <= today and not r['waiting_on']:
            if t['inspection'] or True:
                tool('set_task_status', {'task': t['id'], 'status': 'in_progress', 'percent': 10}, actor='user'); n += 1
        elif t['status'] == 'in_progress':
            slip = rnd.choice([0, 0, 0, 1, 2]) if not t['inspection'] else 0
            if end + dt.timedelta(days=slip) <= today:
                r2 = tool('set_task_status', {'task': t['id'], 'status': 'done'}, actor='user')
                if r2['ok']: n += 1; say(f'done: {t["name"]}')
                else: problems.append(f'{today} cannot finish {t["id"]} {t["name"]}: {r2["error"]}')
            else:
                span = max(1, (end - start).days + 1); pct = min(90, int(100 * ((today - start).days + 1) / span))
                if pct > t['percent'] + 20: tool('set_task_status', {'task': t['id'], 'status': 'in_progress', 'percent': pct}, actor='user')
    return n

# One-time scripted events (owner discoveries on site)
events = {
    '2027-01-25': lambda p: ok('add_issue', {'title': 'Egress window rough opening sill measured 46 in', 'severity': 'high', 'element': 'O-001', 'detail': 'Code max is 44 in'}, actor='user'),
    '2027-02-02': lambda p: ok('record_as_built', {'id': 'F-005', 'pos': [68.5, 233.0], 'note': 'Shower pan shifted 2.5in east, 1in south to clear stud', 'verified_by': 'owner'}, actor='user'),
    '2027-02-09': lambda p: ok('add_rfi', {'question': 'Can the ejector discharge tie into the existing 3in stack?', 'to': next(x['id'] for x in p['parties'] if 'plumbing' in x['trades'] and x['status'] == 'hired') if any('plumbing' in x['trades'] and x['status'] == 'hired' for x in p['parties']) else p['parties'][0]['id'], 'impacts_cost': True}, actor='user'),
    '2027-02-16': lambda p: ok('add_change', {'title': 'Add second row of recessed lights in rec room', 'party': next((x['id'] for x in p['parties'] if 'electrical' in x['trades'] and x['status'] == 'hired'), p['parties'][0]['id']), 'delta': 640, 'delta_days': 1, 'reason': 'Owner request'}, actor='user'),
}

end_date = dt.date.fromisoformat(args.until)
day_n = 0
while today <= end_date:
    if today.weekday() < 5:  # business days
        p = project()
        ev = events.get(today.isoformat())
        if ev:
            try: ev(p)
            except Exception as e: problems.append(f'{today} event failed: {e}')
        changed = world_step(p)
        if changed: p = project()
        # agent works the queue, possibly several passes while it makes progress
        for _ in range(3):
            took = agent_step(p)
            if not took: break
            p = project()
        execution_step(p)
        # money: pay milestones when tasks of a package finish
        p = project()
        for pay in p['payments']:
            if pay['paid'] is None and pay['package_id']:
                tasks = [t for t in p['tasks'] if t['package_id'] == pay['package_id']]
                if tasks and all(t['status'] == 'done' for t in tasks) and 'Final' in pay['label'] or pay['label'].startswith('Payment in full') and tasks and all(t['status'] == 'done' for t in tasks):
                    ok('mark_paid', {'payment': pay['id'], 'waiver': rnd.random() < 0.8}, actor='user')
        p = project()
        if all(t['status'] == 'done' for t in p['tasks']) and p['tasks']:
            say('ALL TASKS DONE'); break
    today += dt.timedelta(days=1)
    day_n += 1

final = project()
brief = ok('brief')['value']
print('=== simulation finished', today)
print('tasks done', brief['progress']['tasks_done'], '/', brief['progress']['tasks_total'], '| finish', brief['schedule']['projected_finish'])
print('budget', brief['budget'])
print('parties', len(final['parties']), 'quotes', len(final['quotes']), 'payments', len(final['payments']), 'issues', len(final['issues']))
print('open next actions:', brief['next_action_count'])
for a in brief['next_actions'][:8]: print('  -', a['priority'], a['text'])
print('--- problems (%d)' % len(problems))
seen = set()
for pr in problems:
    key = pr.split(' ', 1)[1][:90]
    if key in seen: continue
    seen.add(key); print(' *', pr[:300])
json.dump(log, open('/tmp/bpm-sim-log.json', 'w'), indent=1)
