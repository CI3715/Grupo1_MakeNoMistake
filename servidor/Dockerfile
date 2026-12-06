# Imagen de producción del servidor FastAPI de Cuentas Claras (Entrega 10, ADR-019).
# Usa Python 3.13 y dependencias congeladas de uv.lock, sin herramientas de desarrollo
# y ejecutando bajo un usuario sin privilegios.
FROM ghcr.io/astral-sh/uv:python3.13-bookworm-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    UV_COMPILE_BYTECODE=1 \
    UV_LINK_MODE=copy \
    PORT=8000

WORKDIR /app

# 1. Instalar únicamente las dependencias de producción fijadas en uv.lock
COPY pyproject.toml uv.lock ./
RUN uv sync --frozen --no-dev --no-install-project

# 2. Copiar el código fuente del servidor (sin .env ni pruebas, filtrados por .dockerignore)
COPY *.py ./

# 3. Ejecutar con usuario no-root
RUN groupadd --system appuser && useradd --system --gid appuser appuser \
    && chown -R appuser:appuser /app
USER appuser

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD /app/.venv/bin/python -c "import os, urllib.request; urllib.request.urlopen(f'http://127.0.0.1:{os.environ.get(\"PORT\", \"8000\")}/ping', timeout=3)"

CMD ["sh", "-c", "exec /app/.venv/bin/uvicorn main:app --host 0.0.0.0 --port ${PORT:-8000}"]
