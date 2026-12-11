int __usercall sub_526160@<eax>(int a1@<eax>, int a2@<edx>)
{
  const char *v2; // eax
  int result; // eax
  const char *v4; // [esp-Ch] [ebp-118h]
  char v5[260]; // [esp+0h] [ebp-10Ch] BYREF
  int v6; // [esp+104h] [ebp-8h]
  int v7; // [esp+108h] [ebp-4h]

  v7 = a1;
  v6 = a2;
  v6 = dword_5BA1D0[a2];
  v4 = off_5BF2B8[a1];
  v2 = (const char *)sub_4FC9D0();
  sprintf_(v5, "%sAudio\\%s\\%s%02d", v2, v4, aTrack, v6);
  result = sub_525EB0();
  if ( result != 0 )
    dword_87F340 = 1;
  return result;
}
