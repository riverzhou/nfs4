void __thiscall __spoils<ecx> sub_504BDC(void *this)
{
  DWORD ModuleFileNameA; // eax
  CHAR *v2; // edi
  DWORD v3; // ecx
  int v4; // ecx
  _BYTE *v5; // ebx
  int v6; // ecx
  int v7; // eax
  const CHAR *v8; // esi
  const CHAR *v9; // edi
  char v10; // al
  CHAR v11[8128]; // [esp-2020h] [ebp-2020h] BYREF
  CHAR v12; // [esp-60h] [ebp-60h] BYREF
  CHAR v13; // [esp-30h] [ebp-30h] BYREF
  void *v14; // [esp-18h] [ebp-18h]
  _UNKNOWN **v15; // [esp-10h] [ebp-10h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  v15 = &retaddr;
  v14 = this;
  sub_566A14(52, aDx6);
  sub_566AAC();
  sub_504B90();
  ModuleFileNameA = GetModuleFileNameA(nullptr, Filename, 0xF0u);
  v2 = &Filename[ModuleFileNameA];
  v3 = 260 - ModuleFileNameA;
  while ( *v2 != 92 )
  {
    --v2;
    ++v3;
  }
  sub_566A8C(v3 - 1);
  sub_566A8C(v4);
  v5 = v2 + 2;
  sub_566A8C(v6);
  GetPrivateProfileStringA(aThrash, aType_0, nullptr, &v13, 0x10u, Filename);
  sub_566AAC();
  v7 = 0;
  if ( v13 == 100 )
  {
    LOBYTE(v7) = 8;
  }
  else if ( v13 == 118 )
  {
    LOBYTE(v7) = 4;
  }
  else
  {
    LOBYTE(v7) = v13 == 115;
  }
  dword_8287C0 = v7;
  dword_8287D4 = GetPrivateProfileIntA(aThrash, aFogsupport, 0, Filename) != 0;
  if ( GetPrivateProfileIntA(aThrash, aDirectdrawlagf, 0, Filename) != 0 )
    sub_504B70();
  v8 = v11;
  if ( GetPrivateProfileSectionA(aEnv, v11, 0x2000u, Filename) != 0 )
  {
LABEL_12:
    while ( *v8 != 0 )
    {
      v9 = v8;
      while ( 1 )
      {
        v10 = *v8++;
        if ( v10 == 61 )
          break;
        if ( v10 == 0 )
          goto LABEL_12;
      }
      *((_BYTE *)v8 - 1) = 0;
      SetEnvironmentVariableA(v9, v8);
      v8 += strlen(v8) + 1;
    }
  }
  GetPrivateProfileStringA(aThrash, aFile, nullptr, &v12, 0x40u, Filename);
  sub_566AAC();
  *v5 = 0;
  sub_566914();
  sub_566A8C(&Filename[259] - v5);
}
