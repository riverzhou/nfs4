int sub_4208C0()
{
  int result; // eax
  CHAR strReturnString[128]; // [esp+0h] [ebp-80h] BYREF

  mciSendStringA(aStatusCdaudioN, strReturnString, 0x80u, nullptr);
  result = atoi_();
  dword_5CEA78 = result;
  return result;
}
