#include "routes.h"

#include <arpa/inet.h>
#include <errno.h>
#include <linux/if_arp.h>
#include <linux/rtnetlink.h>
#include <string.h>
#include <unistd.h>

const char* destination(const struct network_options* options,
                        enum destination target)
{
  const char* const addresses[TARGETS] = {options->primary, options->secondary,
                                          "1.1.1.1", "2606:4700:4700::1111",
                                          options->vpn_address};
  return addresses[target];
}

int routes_open(struct routes* r)
{
  *r = (struct routes){.fd = socket(AF_NETLINK,
                                    SOCK_RAW | SOCK_NONBLOCK | SOCK_CLOEXEC,
                                    NETLINK_ROUTE),
                       .dirty = true};
  if (r->fd < 0)
    return -errno;
  const struct sockaddr_nl addr = {
      .nl_family = AF_NETLINK,
      .nl_groups = RTMGRP_LINK | RTMGRP_IPV4_ROUTE | RTMGRP_IPV6_ROUTE |
                   RTMGRP_IPV4_IFADDR | RTMGRP_IPV6_IFADDR | RTMGRP_IPV4_RULE};
  if (bind(r->fd, (const struct sockaddr*)&addr, sizeof(addr)) < 0)
    return -errno;
  const int group = RTNLGRP_IPV6_RULE;
  if (setsockopt(r->fd, SOL_NETLINK, NETLINK_ADD_MEMBERSHIP, &group,
                 sizeof(group)) < 0)
    return -errno;
  return 0;
}

struct query
{
  struct nlmsghdr header;
  struct rtmsg route;
  struct rtattr dst;
  unsigned char address[16];
};

// ask the kernel to evaluate the user's policy rules, including wg-quick tables
static int lookup_(struct query* q, const char* address)
{
  const bool v6 = strchr(address, ':') != NULL;
  const unsigned short bytes = v6 ? 16 : 4;
  q->route.rtm_family = v6 ? AF_INET6 : AF_INET;
  q->route.rtm_dst_len = v6 ? 128 : 32;
  q->dst.rta_type = RTA_DST;
  q->dst.rta_len = (unsigned short)(sizeof(q->dst) + bytes);
  q->header.nlmsg_len =
      (unsigned)(sizeof(q->header) + sizeof(q->route) + q->dst.rta_len);
  if (inet_pton(q->route.rtm_family, address, q->address) != 1)
    return -EINVAL;
  return 0;
}

static int request_(struct routes* r, const struct network_options* cfg)
{
  struct query q = {
      .header = {.nlmsg_type = r->phase == LINKS ? RTM_GETLINK : RTM_GETROUTE,
                 .nlmsg_flags = NLM_F_REQUEST,
                 .nlmsg_seq = ++r->sequence}};
  if (r->phase == LOOKUP) {
    const int rc = lookup_(&q, destination(cfg, r->target));
    if (rc < 0)
      return rc;
  }
  else {
    q.header.nlmsg_flags |= NLM_F_DUMP;
    q.header.nlmsg_len = r->phase == LINKS
                             ? NLMSG_LENGTH(sizeof(struct ifinfomsg))
                             : NLMSG_LENGTH(sizeof(struct rtmsg));
  }
  const struct sockaddr_nl kernel = {.nl_family = AF_NETLINK};
  if (sendto(r->fd, &q, q.header.nlmsg_len, 0, (const struct sockaddr*)&kernel,
             sizeof(kernel)) < 0)
    return -errno;
  return 0;
}

static const struct rtattr* attribute_(const void* data, size_t size,
                                       unsigned type)
{
  const unsigned char* cursor = data;
  while (size >= sizeof(struct rtattr)) {
    const struct rtattr* attr = (const void*)cursor;
    const size_t bytes = attr->rta_len;
    if (bytes < sizeof(*attr) || bytes > size)
      break;
    if ((attr->rta_type & NLA_TYPE_MASK) == type)
      return attr;
    const size_t step = (bytes + 3U) & ~(size_t)3;
    if (step > size)
      break;
    cursor += step;
    size -= step;
  }
  return NULL;
}

static const char* text_(const struct rtattr* attr)
{
  if (!attr || !memchr(RTA_DATA(attr), 0, RTA_PAYLOAD(attr)))
    return "";
  return RTA_DATA(attr);
}

static int link_(struct routes* r, const struct nlmsghdr* h)
{
  const struct ifinfomsg* info = NLMSG_DATA(h);
  if (h->nlmsg_len < NLMSG_LENGTH(sizeof(*info)))
    return -EBADMSG;
  const unsigned flags = info->ifi_flags;
  if (!(flags & IFF_UP) || !(flags & IFF_LOWER_UP) || (flags & IFF_LOOPBACK))
    return 0;
  const size_t len = h->nlmsg_len - NLMSG_LENGTH(sizeof(*info));
  const struct rtattr* meta = attribute_(info + 1, len, IFLA_LINKINFO);
  const char* kind =
      meta
          ? text_(attribute_(RTA_DATA(meta), RTA_PAYLOAD(meta), IFLA_INFO_KIND))
          : "";
  const unsigned index = (unsigned)info->ifi_index;
  if (!strcmp(kind, "wireguard")) {
    const char* name = text_(attribute_(info + 1, len, IFLA_IFNAME));
    if (!*name || strlen(name) >= IFNAMSIZ)
      return -EBADMSG;
    if (r->pending.count == MAX_TUNNELS)
      return -E2BIG;
    struct tunnel* tunnel = &r->pending.tunnels[r->pending.count++];
    stpcpy(tunnel->name, name);
    tunnel->index = index;
  }
  else if (info->ifi_type == ARPHRD_ETHER) {
    if (r->count == MAX_LINKS)
      return -E2BIG;
    r->physical[r->count++] = index;
  }
  return 0;
}

static unsigned interface_(const struct nlmsghdr* h)
{
  const struct rtmsg* route = NLMSG_DATA(h);
  const size_t len = h->nlmsg_len - NLMSG_LENGTH(sizeof(*route));
  const struct rtattr* attr = attribute_(route + 1, len, RTA_OIF);
  if (!attr || RTA_PAYLOAD(attr) != sizeof(unsigned))
    return 0;
  return *(const unsigned*)RTA_DATA(attr);
}

static int route_(struct routes* r, const struct nlmsghdr* h)
{
  const struct rtmsg* route = NLMSG_DATA(h);
  if (h->nlmsg_len < NLMSG_LENGTH(sizeof(*route)))
    return -EBADMSG;
  if (route->rtm_type != RTN_UNICAST)
    return 0;
  const unsigned index = interface_(h);
  if (r->phase == LOOKUP)
    r->pending.via[r->target] = index;
  else if (!route->rtm_dst_len) {
    for (size_t i = 0; i < r->count; i++)
      if (r->physical[i] == index) {
        r->pending.uplink = true;
        r->pending.gateway = index;
      }
  }
  return 0;
}

static int consume_(struct routes* r, const struct nlmsghdr* h)
{
  if (h->nlmsg_seq != r->sequence || !h->nlmsg_seq) {
    r->dirty = true;
    return 0;
  }
  if (h->nlmsg_flags & NLM_F_DUMP_INTR)
    r->dirty = true;
  if (h->nlmsg_type == NLMSG_DONE)
    return 1;
  if (h->nlmsg_type == NLMSG_ERROR) {
    if (h->nlmsg_len < NLMSG_LENGTH(sizeof(struct nlmsgerr)))
      return -EBADMSG;
    const struct nlmsgerr* err = NLMSG_DATA(h);
    if (r->phase == LOOKUP &&
        (err->error == -ENETUNREACH || err->error == -EHOSTUNREACH ||
         err->error == -EACCES || err->error == -EINVAL))
      return 1;
    return err->error;
  }
  if (h->nlmsg_type == RTM_NEWLINK)
    return link_(r, h);
  if (h->nlmsg_type == RTM_NEWROUTE) {
    const int rc = route_(r, h);
    return rc < 0 ? rc : r->phase == LOOKUP;
  }
  return 0;
}

static int advance_(struct routes* r, const struct network_options* cfg)
{
  if (r->phase == LINKS)
    r->phase = DEFAULTS;
  else if (r->phase == DEFAULTS) {
    r->phase = LOOKUP;
    r->target = PRIMARY;
  }
  else {
    ++r->target;
    if (r->target == TARGETS || !*destination(cfg, r->target)) {
      r->phase = IDLE;
      return 1;
    }
  }
  return request_(r, cfg);
}

static int receive_(struct routes* r, const struct network_options* cfg)
{
  _Alignas(struct nlmsghdr) unsigned char buffer[65536];
  struct sockaddr_nl from = {0};
  socklen_t size = sizeof(from);
  const ssize_t bytes = recvfrom(r->fd, buffer, sizeof(buffer), MSG_TRUNC,
                                 (struct sockaddr*)&from, &size);
  if (bytes < 0)
    return -errno;
  if ((size_t)bytes > sizeof(buffer))
    return -EMSGSIZE;
  if (from.nl_pid)
    return 0;
  unsigned left = (unsigned)bytes;
  int result = 0;
  for (struct nlmsghdr* h = (void*)buffer; NLMSG_OK(h, left);
       h = NLMSG_NEXT(h, left))
  {
    int rc = consume_(r, h);
    if (rc > 0)
      rc = advance_(r, cfg);
    if (rc < 0)
      return rc;
    if (rc > 0)
      result = rc;
  }
  return result;
}

int routes_read(struct routes* r, const struct network_options* cfg)
{
  int rc;
  do {
    rc = receive_(r, cfg);
  } while (rc == 0 || rc == -EINTR);
  if (rc < 0 && rc != -EAGAIN)
    return rc;
  if (r->phase == IDLE && r->dirty) {
    r->dirty = false;
    r->count = 0;
    r->pending = (struct paths){0};
    r->phase = LINKS;
    return request_(r, cfg);
  }
  return rc > 0 ? rc : 0;
}
