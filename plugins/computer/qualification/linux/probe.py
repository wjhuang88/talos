import json, subprocess
p = subprocess.Popen(['/candidate','mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def send(obj):
    p.stdin.write(json.dumps(dict(jsonrpc='2.0', **obj))+'\n')
    p.stdin.flush()
def call(i, method, params):
    send(dict(id=i,method=method,params=params))
    while line:=p.stdout.readline():
        obj=json.loads(line)
        if obj.get('id')==i:
            return obj
    raise RuntimeError('unexpected EOF')
print(call(1,'initialize',dict(protocolVersion='2024-11-05',capabilities={},clientInfo=dict(name='fixture',version='1'))))
send(dict(method='notifications/initialized'))
print(call(2,'tools/call',dict(name='press_key',arguments=dict(title='Fixture-A',key='x'))))
p.stdin.close()
p.wait(timeout=5)
