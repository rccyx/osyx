#include "assets.h"

#include <errno.h>
#include <netinet/in.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

#define SOCKET "/run/bootscreen.sock"

static bool send_(int fd, struct span bytes)
{
  size_t offset = 0;
  while (offset < bytes.size) {
    const ssize_t count =
        send(fd, bytes.data + offset, bytes.size - offset, MSG_NOSIGNAL);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count <= 0) {
      return false;
    }
    offset += (size_t)count;
  }
  return true;
}

static bool receive_(int fd, struct buffer buffer)
{
  size_t offset = 0;
  while (offset < buffer.size) {
    const ssize_t count =
        recv(fd, buffer.data + offset, buffer.size - offset, 0);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count <= 0) {
      return false;
    }
    offset += (size_t)count;
  }
  return true;
}

static struct status transfer_(void)
{
  return status_fail((struct cause){STATUS_TRANSFER, "bootscreen sync failed"});
}

static bool stream_(int fd, const struct bundle* bundle)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    const struct span bytes = assets_bytes(bundle, index);
    const uint32_t size = htonl((uint32_t)bytes.size);
    unsigned char wire[sizeof size];
    memcpy(wire, &size, sizeof size);
    if (!send_(fd, (struct span){wire, sizeof wire}) || !send_(fd, bytes)) {
      return false;
    }
  }
  unsigned char status = 0;
  return shutdown(fd, SHUT_WR) == 0 &&
         receive_(fd, (struct buffer){&status, 1}) && status == 1;
}

static struct status collect_(int fd, struct bundle* bundle)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    unsigned char wire[sizeof(uint32_t)];
    if (!receive_(fd, (struct buffer){wire, sizeof wire})) {
      return transfer_();
    }
    uint32_t network;
    memcpy(&network, wire, sizeof network);
    const size_t size = ntohl(network);
    if (size == 0 || size > ASSETS_IMAGE_MAX ||
        size > ASSETS_BUNDLE_MAX - bundle->used ||
        !receive_(fd, (struct buffer){bundle->bytes + bundle->used, size}))
    {
      return transfer_();
    }
    bundle->images[index].offset = bundle->used;
    bundle->images[index].size = size;
    bundle->used += size;
    const struct status checked = assets_check(bundle, index);
    if (checked.code != STATUS_OK) {
      return checked;
    }
  }
  unsigned char trailing;
  return recv(fd, &trailing, 1, 0) == 0 ? status_ok() : transfer_();
}

struct status assets_send(const struct bundle* bundle)
{
  const int fd = socket(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0);
  if (fd < 0) {
    return status_errno("socket", errno);
  }
  struct sockaddr_un address = {.sun_family = AF_UNIX};
  memcpy(address.sun_path, SOCKET, sizeof SOCKET);
  struct sockaddr* generic = (struct sockaddr*)&address;
  if (connect(fd, generic, sizeof address) != 0) {
    const struct status failed = status_errno(SOCKET, errno);
    close(fd);
    return failed;
  }
  const bool sent = stream_(fd, bundle);
  close(fd);
  return sent ? status_ok() : transfer_();
}

struct status assets_receive(int socket, struct bundle* bundle)
{
  const struct timeval timeout = {.tv_sec = 30};
  if (setsockopt(socket, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof timeout) !=
      0)
  {
    return status_errno("socket timeout", errno);
  }
  return collect_(socket, bundle);
}

void assets_reply(int socket, bool success)
{
  unsigned char status = success ? 1 : 0;
  // the client treats a missing reply as failure, so a lost reply is safe
  (void)send_(socket, (struct span){&status, 1});
}
