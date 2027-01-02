#include "bus/request.h"

#include <string.h>

static int read_text_(sd_bus_message* msg, const char** text)
{
  const char* type;
  const int rc = sd_bus_message_peek_type(msg, NULL, &type);
  if (rc < 0)
    return rc;
  if (strcmp(type, "s") != 0)
    return sd_bus_message_skip(msg, "v");
  return sd_bus_message_read(msg, "v", "s", text);
}

// urgency is a byte in the standard, and Chromium sends a uint32
static int read_number_(sd_bus_message* msg, int64_t* number)
{
  const char* type;
  int rc = sd_bus_message_peek_type(msg, NULL, &type);
  if (rc < 0)
    return rc;
  if (!strcmp(type, "y")) {
    uint8_t byte = 0;
    rc = sd_bus_message_read(msg, "v", "y", &byte);
    *number = byte;
  }
  else if (!strcmp(type, "u")) {
    uint32_t natural = 0;
    rc = sd_bus_message_read(msg, "v", "u", &natural);
    *number = natural;
  }
  else if (!strcmp(type, "i") || !strcmp(type, "b")) {
    int32_t integer = 0;
    rc = sd_bus_message_read(msg, "v", *type == 'i' ? "i" : "b", &integer);
    *number = integer;
  }
  else {
    rc = sd_bus_message_skip(msg, "v");
  }
  return rc;
}

static int read_urgency_(sd_bus_message* msg, struct request* request)
{
  int64_t urgency = 1;
  const int rc = read_number_(msg, &urgency);
  request->urgent = urgency == 2;
  return rc;
}

static int read_progress_(sd_bus_message* msg, struct request* request)
{
  int64_t progress = -1;
  const int rc = read_number_(msg, &progress);
  request->measured = progress >= 0;
  if (request->measured)
    request->progress = progress > 100 ? 100 : (unsigned)progress;
  return rc;
}

static int read_transient_(sd_bus_message* msg, struct request* request)
{
  int64_t transient = 0;
  const int rc = read_number_(msg, &transient);
  request->transient = transient > 0;
  return rc;
}

static int read_tag_(sd_bus_message* msg, struct request* request)
{
  return read_text_(msg, &request->tag);
}

// the standard puts a picture above the program's own icon
static int read_image_(sd_bus_message* msg, struct request* request)
{
  return read_text_(msg, &request->icon);
}

static int read_square_(sd_bus_message* msg, struct pixels* pixels)
{
  int alpha = 0;
  int rc = sd_bus_message_enter_container(msg, 'r', "iiibiiay");
  if (rc >= 0)
    rc = sd_bus_message_read(msg, "iiibii", &pixels->width, &pixels->height,
                             &pixels->stride, &alpha, &pixels->bits,
                             &pixels->channels);
  if (rc >= 0)
    rc = sd_bus_message_read_array(msg, 'y', &pixels->bytes, &pixels->size);
  pixels->alpha = alpha != 0;
  return rc < 0 ? rc : sd_bus_message_exit_container(msg);
}

static int read_pixels_(sd_bus_message* msg, struct request* request)
{
  const char* type;
  int rc = sd_bus_message_peek_type(msg, NULL, &type);
  if (rc < 0)
    return rc;
  if (strcmp(type, "(iiibiiay)") != 0)
    return sd_bus_message_skip(msg, "v");
  rc = sd_bus_message_enter_container(msg, 'v', "(iiibiiay)");
  if (rc >= 0)
    rc = read_square_(msg, &request->pixels);
  return rc < 0 ? rc : sd_bus_message_exit_container(msg);
}

// some have an old spelling that programs still send
static const struct
{
  const char* name;
  int (*read)(sd_bus_message* msg, struct request* request);
} HINTS[] = {{"urgency", read_urgency_},
             {"value", read_progress_},
             {"transient", read_transient_},
             {"x-canonical-private-synchronous", read_tag_},
             {"x-dunst-stack-tag", read_tag_},
             {"image-path", read_image_},
             {"image_path", read_image_},
             {"image-data", read_pixels_},
             {"image_data", read_pixels_},
             {"icon_data", read_pixels_}};

static int read_hint_(sd_bus_message* msg, struct request* request)
{
  const char* name;
  const int rc = sd_bus_message_read(msg, "s", &name);
  if (rc < 0)
    return rc;
  for (size_t i = 0; i < sizeof(HINTS) / sizeof(*HINTS); i++)
    if (!strcmp(HINTS[i].name, name))
      return HINTS[i].read(msg, request);
  return sd_bus_message_skip(msg, "v");
}

static int read_hints_(sd_bus_message* msg, struct request* request)
{
  int rc = sd_bus_message_enter_container(msg, 'a', "{sv}");
  if (rc < 0)
    return rc;
  while ((rc = sd_bus_message_enter_container(msg, 'e', "sv")) > 0) {
    rc = read_hint_(msg, request);
    if (rc >= 0)
      rc = sd_bus_message_exit_container(msg);
    if (rc < 0)
      return rc;
  }
  return rc < 0 ? rc : sd_bus_message_exit_container(msg);
}

// the design has no buttons, only the card itself can be clicked
static int read_actions_(sd_bus_message* msg, struct request* request)
{
  int rc = sd_bus_message_enter_container(msg, 'a', "s");
  if (rc < 0)
    return rc;
  const char* key;
  const char* label;
  while ((rc = sd_bus_message_read(msg, "s", &key)) > 0) {
    if (!strcmp(key, "default"))
      request->clickable = true;
    rc = sd_bus_message_read(msg, "s", &label);
    // a key without a label is a broken list, and it ends there
    if (rc <= 0)
      break;
  }
  return rc < 0 ? rc : sd_bus_message_exit_container(msg);
}

int read_request(sd_bus_message* msg, struct request* request)
{
  const char* sender = sd_bus_message_get_sender(msg);
  *request = (struct request){.sender = sender ? sender : "", .tag = ""};
  int rc =
      sd_bus_message_read(msg, "susss", &request->program, &request->replaces,
                          &request->icon, &request->title, &request->body);
  if (rc >= 0)
    rc = read_actions_(msg, request);
  if (rc >= 0)
    rc = read_hints_(msg, request);
  if (rc >= 0)
    rc = sd_bus_message_read(msg, "i", &request->timeout);
  return rc;
}
