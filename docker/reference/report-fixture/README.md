# The report server of the sample application

A small MCP server that answers with a build report. Its tool `latest_build` reads `build.json`, and `read_report.py` starts the
server, finds the tool and checks the answer. It needs no CMDOP account and no network:

```sh
docker build -t cmdop-report-fixture reference/report-fixture
docker run --rm --network none cmdop-report-fixture python /opt/report/read_report.py
```

```json
{"job": "demo-build", "tests_passed": 3, "tests_failed": 0}
```

An MCP client on your computer can start it as `docker run --rm -i --network none cmdop-report-fixture`.

The [sample application](../report-app/README.md) puts this server, the CMDOP client and the Python SDK into one image.
