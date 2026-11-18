import json
t = json.load(open('/tmp/l4l_out/l4l.json'))
for p, v in t.items():
    m = v['d']['miss']; mr = {x['id']: x for x in v['mplcp']}
    b = mr['6a']['ms'] + mr['6b']['ms']
    both = m['both_ms'] + m['only_mplcp_ms']
    R = sum(x['ms'] for k, x in mr.items() if k[0] in '1234' or k in ('5b', '6a', '6b'))
    lg = m['both_ms'] + m['only_mplcp_ms']
    print('INFL', p, 'R', round(R), 'logged', round(lg), 'infl', round(lg / R, 3), 'share', round(m['only_mplcp_ms'] / lg, 3), 'corrected', round(m['only_mplcp_ms'] / lg * R))
    print(p, 'unlogged builds 6a+6b', round(b), 'logged build+expand all', round(both), 'logged build only', round(m['only_mplcp_build_ms']), 'failed logged', round(m['failed_ms']),
          'unlogged failed', round(sum(x['ms'] for k, x in mr.items() if k.startswith('5a'))), 'logged total', round(m['mplcp_logged_total_ms']), 'plain', round(v['d']['plain']['mplcp']))
