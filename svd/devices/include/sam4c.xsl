<?xml version="1.0" encoding="utf-8"?>
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <!-- Both core views describe the same device peripherals and interrupts. -->
  <xsl:template match="/device/name">
    <name><xsl:value-of select="substring-before(., '_0')"/></name>
  </xsl:template>
</xsl:stylesheet>
