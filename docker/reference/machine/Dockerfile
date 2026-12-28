# syntax=docker/dockerfile:1.7
FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS base
RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home --home-dir /home/cmdop cmdop

FROM base AS machine
RUN apt-get update && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*
# A changed stable installer invalidates the binary installation layer.
ADD https://install.cmdop.ai/ /tmp/install-cmdop.sh
RUN CMDOP_INSTALL_DIR=/usr/local/bin sh /tmp/install-cmdop.sh

# `slim`: the client alone.
FROM base AS slim
LABEL org.opencontainers.image.title="CMDOP" \
      org.opencontainers.image.description="A container as one more computer in your CMDOP account: your AI agents and your code run commands and move files in it." \
      org.opencontainers.image.source="https://github.com/commandoperator/cmdop-docker" \
      org.opencontainers.image.documentation="https://docs.cmdop.ai/reference/sdk/docker" \
      org.opencontainers.image.url="https://cmdop.ai"
RUN install -d -o 10001 -g 10001 /opt/cmdop/bin
COPY --from=machine --chmod=0755 /usr/local/bin/cmdop /opt/cmdop/bin/cmdop
RUN ln -s /opt/cmdop/bin/cmdop /usr/local/bin/cmdop
COPY --chmod=0755 cmdop-start /usr/local/bin/cmdop-start
USER cmdop
ENV HOME=/home/cmdop LANG=C.UTF-8
WORKDIR /home/cmdop
# tini takes care of what the commands of an agent leave behind; CMDOP updates itself under it.
ENTRYPOINT ["/usr/bin/tini", "--", "/usr/local/bin/cmdop-start"]

# `latest`: with the tools that an agent reaches for first.
FROM slim
USER root
RUN apt-get update && apt-get install -y --no-install-recommends \
      curl file git jq less openssh-client procps python3 python3-pip python3-venv ripgrep rsync unzip wget xz-utils zip \
    && rm -rf /var/lib/apt/lists/*
USER cmdop
