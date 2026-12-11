int __fastcall sub_4EB870(int a1)
{
  __int64 v1; // kr00_8
  int result; // eax
  int v3; // [esp+0h] [ebp-22Ch]
  char v4[8]; // [esp+1F8h] [ebp-34h] BYREF
  char v5[8]; // [esp+204h] [ebp-28h] BYREF
  int v6; // [esp+210h] [ebp-1Ch]
  int v7; // [esp+214h] [ebp-18h]
  int v8; // [esp+218h] [ebp-14h]
  int v9; // [esp+21Ch] [ebp-10h]
  int v10; // [esp+220h] [ebp-Ch]
  int i; // [esp+224h] [ebp-8h]
  int v12; // [esp+228h] [ebp-4h]

  if ( word_82650C != 0 )
  {
    for ( i = 0; (__int16)i < SHIWORD(dword_826566); ++i )
      sub_4FBF90();
  }
  else
  {
    v7 = (__int16)sub_4FBBA0();
    v1 = sub_472920();
    i = HIDWORD(v1);
    v6 = v1;
    while ( (__int16)i < SHIWORD(dword_826566) )
    {
      v12 = sub_4FBBA0();
      if ( (_WORD)v12 != 0xFFFF && (__int16)v12 == v7 && sub_472940() != 0 )
      {
        v4[0] = 18;
        v8 = sub_4EB5D0((int)v4, dword_7C4B40);
        ((void (*)(void))sub_4EB760)();
      }
      sub_4FBF90();
      ++i;
    }
  }
  LOWORD(a1) = word_82650C;
  if ( word_82650C != 0 )
  {
    for ( i = 0; ; ++i )
    {
      result = i;
      if ( (__int16)i >= SHIWORD(dword_826566) )
        break;
      v12 = sub_4FBBA0();
      if ( (_WORD)v12 != 0xFFFF )
      {
        v10 = sub_473410();
        if ( (_WORD)v10 == 0xFFFF )
          sub_4010E0(aHostDoesnTHave);
        if ( sub_472980() != 0 )
        {
          v9 = 0;
          v5[0] = 20;
          v9 = sub_4EB5D0((int)v5, (__int16)v10);
          LOBYTE(v3) = 21;
          sub_4EB760(v3);
        }
      }
      sub_4FBF90();
    }
  }
  else
  {
    for ( i = a1; ; ++i )
    {
      result = i;
      if ( (__int16)i >= SHIWORD(dword_826566) )
        break;
      sub_4FBF90();
    }
  }
  return result;
}
