MCIERROR sub_420B90()
{
  CHAR strReturnString[128]; // [esp+0h] [ebp-Ah] BYREF
  int v2; // [esp+84h] [ebp+7Ah]
  int v3; // [esp+88h] [ebp+7Eh]

  v2 = dword_7C3CF8;
  v3 = dword_7C3CEC;
  dword_5CEA70 = 0;
  if ( dword_7C3CF8 == 0 && v3 == 0 )
  {
    mciSendStringA(aStatusCdaudioC, strReturnString, 0x80u, nullptr);
    dword_5ADCEC = atoi_();
  }
  return mciSendStringA(aStopCdaudio, nullptr, 0, nullptr);
}
