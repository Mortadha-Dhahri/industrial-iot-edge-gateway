FROM python:3.12-slim

WORKDIR /app

COPY requirements.txt .

RUN pip install --no-cache-dir -r requirements.txt

COPY device.py .

EXPOSE 5020

HEALTHCHECK --interval=10s --timeout=3s --retries=3 --start-period=5s \
    CMD python -c "import socket; s=socket.create_connection(('127.0.0.1', 5020), timeout=2); s.close()"

CMD ["python", "device.py"]