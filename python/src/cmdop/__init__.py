"""cmdop: your machines' tools from a program, the same tools agents use through MCP.

```python
import cmdop
with cmdop.connect() as c:            # CMDOP_TOKEN, CMDOP_URL
    box = c.machine("box")
    print(box.run("uptime").stdout)
    print(c.showtime_guide(language="en"))   # the server's own tools are client methods
```
"""

from ._async import AsyncClient, AsyncMachine, AsyncRun, connect_async
from ._client import Client, Machine, Piece, Run, connect
from ._diagnostics import AttemptDiagnostic
from ._errors import CarrierError, CmdopError
from ._screen import DecodedImage, Screenshot
from ._upload import UploadError, UploadProgress, upload_file, upload_file_async
from ._version import __version__
from .carriers import AsyncMemoryCarrier, MemoryCarrier
from .generated.call import ENVELOPE_MAX_BYTES, ERROR_CODES, PIECE_MAX_BYTES
from .generated.rows import MachineRow
from .generated.server import SERVER_TOOLS
from .generated.tools import GROUPS, TOOLS

__all__ = [
    "ENVELOPE_MAX_BYTES",
    "ERROR_CODES",
    "GROUPS",
    "PIECE_MAX_BYTES",
    "SERVER_TOOLS",
    "TOOLS",
    "AsyncClient",
    "AsyncMachine",
    "AsyncMemoryCarrier",
    "AsyncRun",
    "AttemptDiagnostic",
    "CarrierError",
    "Client",
    "CmdopError",
    "DecodedImage",
    "Machine",
    "MachineRow",
    "MemoryCarrier",
    "Piece",
    "Run",
    "Screenshot",
    "UploadError",
    "UploadProgress",
    "connect",
    "connect_async",
    "upload_file",
    "upload_file_async",
    "__version__",
]
