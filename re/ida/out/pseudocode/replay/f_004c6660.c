// string '%sghost.gst' @ 00598dfd
void sub_4C6660()
{
  const char *v0; // eax
  _BYTE v1[256]; // [esp+0h] [ebp-100h] BYREF

  if ( dword_7C4BE4 == 0 && dword_7C4BE8 != 0 )
  {
    v0 = (const char *)sub_4FC9D0();
    sprintf_(v1, "%sghost.gst", v0);
    sub_4C62F0((int)v1);
  }
}
