BOOL sub_420E40()
{
  CHAR strReturnString[128]; // [esp+0h] [ebp-84h] BYREF
  int v2; // [esp+80h] [ebp-4h]

  sub_420840();
  mciSendStringA(aStatusCdaudioN_0, strReturnString, 0x80u, nullptr);
  v2 = atoi_();
  return v2 > 1;
}
